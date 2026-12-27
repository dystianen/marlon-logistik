//! Where photo files live: a local folder (dev, tests) or a private
//! Cloudflare R2 bucket (production). Files are always served through the
//! authenticated API, never from a public URL.

use std::path::PathBuf;

use anyhow::{bail, Context};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

#[async_trait]
pub trait Storage: Send + Sync {
    async fn put(&self, key: &str, content_type: &str, bytes: &[u8]) -> anyhow::Result<()>;
    /// `Ok(None)` when the object does not exist.
    async fn get(&self, key: &str) -> anyhow::Result<Option<Vec<u8>>>;
    /// Deleting a missing object is not an error.
    async fn delete(&self, key: &str) -> anyhow::Result<()>;
}

/// Files under a folder on disk; the key is the relative path.
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    pub fn new(root: PathBuf) -> anyhow::Result<LocalStorage> {
        std::fs::create_dir_all(&root).context("create upload dir")?;
        Ok(LocalStorage { root })
    }
}

#[async_trait]
impl Storage for LocalStorage {
    async fn put(&self, key: &str, _content_type: &str, bytes: &[u8]) -> anyhow::Result<()> {
        let full = self.root.join(key);
        if let Some(dir) = full.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        tokio::fs::write(&full, bytes).await?;
        Ok(())
    }

    async fn get(&self, key: &str) -> anyhow::Result<Option<Vec<u8>>> {
        match tokio::fs::read(self.root.join(key)).await {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    async fn delete(&self, key: &str) -> anyhow::Result<()> {
        let full = self.root.join(key);
        match tokio::fs::remove_file(&full).await {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        // Drop the now-empty folder (fails harmlessly when not empty).
        if let Some(dir) = full.parent() {
            let _ = tokio::fs::remove_dir(dir).await;
        }
        Ok(())
    }
}

/// Cloudflare R2 through its S3-compatible API, signed with AWS SigV4.
pub struct R2Storage {
    http: reqwest::Client,
    host: String,
    bucket: String,
    access_key_id: String,
    secret_access_key: String,
}

impl R2Storage {
    pub fn new(
        account_id: &str,
        bucket: &str,
        access_key_id: &str,
        secret_access_key: &str,
    ) -> anyhow::Result<R2Storage> {
        Ok(R2Storage {
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()?,
            host: format!("{account_id}.r2.cloudflarestorage.com"),
            bucket: bucket.to_string(),
            access_key_id: access_key_id.to_string(),
            secret_access_key: secret_access_key.to_string(),
        })
    }

    fn request(
        &self,
        method: reqwest::Method,
        key: &str,
        content_type: Option<&str>,
        body: Vec<u8>,
    ) -> reqwest::RequestBuilder {
        let path = format!(
            "/{}/{}",
            uri_encode(&self.bucket, false),
            uri_encode(key, true)
        );
        let payload_hash = hex::encode(Sha256::digest(&body));
        let now = Utc::now();
        let mut headers: Vec<(String, String)> = vec![
            ("host".into(), self.host.clone()),
            ("x-amz-content-sha256".into(), payload_hash.clone()),
            (
                "x-amz-date".into(),
                now.format("%Y%m%dT%H%M%SZ").to_string(),
            ),
        ];
        if let Some(ct) = content_type {
            headers.push(("content-type".into(), ct.to_string()));
        }
        let auth = sign_v4(&SignInput {
            method: method.as_str(),
            path: &path,
            headers: &headers,
            payload_hash: &payload_hash,
            region: "auto",
            access_key_id: &self.access_key_id,
            secret_access_key: &self.secret_access_key,
            now,
        });
        let mut req = self
            .http
            .request(method, format!("https://{}{path}", self.host))
            .header("authorization", auth);
        for (k, v) in headers.into_iter().filter(|(k, _)| k != "host") {
            req = req.header(k, v);
        }
        req.body(body)
    }
}

#[async_trait]
impl Storage for R2Storage {
    async fn put(&self, key: &str, content_type: &str, bytes: &[u8]) -> anyhow::Result<()> {
        let res = self
            .request(
                reqwest::Method::PUT,
                key,
                Some(content_type),
                bytes.to_vec(),
            )
            .send()
            .await?;
        if !res.status().is_success() {
            bail!(
                "R2 PUT {key}: {} {}",
                res.status(),
                res.text().await.unwrap_or_default()
            );
        }
        Ok(())
    }

    async fn get(&self, key: &str) -> anyhow::Result<Option<Vec<u8>>> {
        let res = self
            .request(reqwest::Method::GET, key, None, Vec::new())
            .send()
            .await?;
        match res.status() {
            s if s.is_success() => Ok(Some(res.bytes().await?.to_vec())),
            reqwest::StatusCode::NOT_FOUND => Ok(None),
            s => bail!("R2 GET {key}: {s} {}", res.text().await.unwrap_or_default()),
        }
    }

    async fn delete(&self, key: &str) -> anyhow::Result<()> {
        let res = self
            .request(reqwest::Method::DELETE, key, None, Vec::new())
            .send()
            .await?;
        // S3 answers 204 for missing objects too.
        if !res.status().is_success() && res.status() != reqwest::StatusCode::NOT_FOUND {
            bail!(
                "R2 DELETE {key}: {} {}",
                res.status(),
                res.text().await.unwrap_or_default()
            );
        }
        Ok(())
    }
}

/// S3 URI encoding: everything except unreserved characters is %-encoded;
/// `/` is kept when encoding an object key path.
fn uri_encode(s: &str, keep_slash: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b'/' if keep_slash => out.push('/'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

struct SignInput<'a> {
    method: &'a str,
    /// Already URI-encoded.
    path: &'a str,
    /// Lowercase names. Every header listed here is signed.
    headers: &'a [(String, String)],
    payload_hash: &'a str,
    region: &'a str,
    access_key_id: &'a str,
    secret_access_key: &'a str,
    now: DateTime<Utc>,
}

/// `Authorization` header value for an S3 request without a query string.
fn sign_v4(i: &SignInput) -> String {
    let amz_date = i.now.format("%Y%m%dT%H%M%SZ").to_string();
    let date = i.now.format("%Y%m%d").to_string();
    let mut headers: Vec<(&str, &str)> = i
        .headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.trim()))
        .collect();
    headers.sort_by(|a, b| a.0.cmp(b.0));
    let canonical_headers: String = headers.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    let signed_headers = headers
        .iter()
        .map(|(k, _)| *k)
        .collect::<Vec<_>>()
        .join(";");
    let canonical_request = format!(
        "{}\n{}\n\n{canonical_headers}\n{signed_headers}\n{}",
        i.method, i.path, i.payload_hash
    );
    let scope = format!("{date}/{}/s3/aws4_request", i.region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        hex::encode(Sha256::digest(canonical_request.as_bytes()))
    );
    let k_date = hmac(format!("AWS4{}", i.secret_access_key).as_bytes(), &date);
    let k_region = hmac(&k_date, i.region);
    let k_service = hmac(&k_region, "s3");
    let k_signing = hmac(&k_service, "aws4_request");
    let signature = hex::encode(hmac(&k_signing, &string_to_sign));
    format!(
        "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
        i.access_key_id
    )
}

fn hmac(key: &[u8], data: &str) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(data.as_bytes());
    mac.finalize().into_bytes().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "GET Object" example from the AWS SigV4 documentation for S3.
    #[test]
    fn sigv4_matches_aws_example() {
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let headers = vec![
            (
                "host".to_string(),
                "examplebucket.s3.amazonaws.com".to_string(),
            ),
            ("range".to_string(), "bytes=0-9".to_string()),
            ("x-amz-content-sha256".to_string(), empty.to_string()),
            ("x-amz-date".to_string(), "20130524T000000Z".to_string()),
        ];
        let auth = sign_v4(&SignInput {
            method: "GET",
            path: "/test.txt",
            headers: &headers,
            payload_hash: empty,
            region: "us-east-1",
            access_key_id: "AKIAIOSFODNN7EXAMPLE",
            secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            now: "2013-05-24T00:00:00Z".parse().unwrap(),
        });
        assert_eq!(
            auth,
            "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, \
             SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, \
             Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    #[test]
    fn uri_encode_keeps_unreserved_and_slash() {
        assert_eq!(
            uri_encode("receipts/1/aB-_.~.jpg", true),
            "receipts/1/aB-_.~.jpg"
        );
        assert_eq!(uri_encode("a b/c", true), "a%20b/c");
        assert_eq!(uri_encode("a/b", false), "a%2Fb");
    }
}
