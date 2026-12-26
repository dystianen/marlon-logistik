//! Reminders created by the hourly job: taxes due, DOs stuck on the road,
//! receivables that have been open for a while.

use chrono::NaiveDate;
use sqlx::PgPool;

use crate::{
    domain::{
        notifications::{self, NewNotification, Notification},
        payments,
    },
    error::AppResult,
    export::xlsx::tax_label,
    util::format_rupiah,
};

/// Days after the DO date before a departed DO without receipt is "stuck".
pub const STUCK_AFTER_DAYS: i64 = 3;
/// Receivable reminder period, in days since the goods were received.
pub const RECEIVABLE_EVERY_DAYS: i64 = 30;
/// Notifications older than this are deleted.
pub const KEEP_DAYS: i32 = 90;

/// The reminder stage for a tax due in `days_left` days (negative = overdue).
/// Only the current stage is created, so a late check never sends old stages.
pub fn tax_stage(days_left: i64) -> Option<&'static str> {
    match days_left {
        d if d < 0 => Some("overdue"),
        0 => Some("d0"),
        1..=7 => Some("d7"),
        8..=30 => Some("d30"),
        _ => None,
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

/// `17 Des 2026`.
pub fn format_date_id(d: NaiveDate) -> String {
    use chrono::Datelike;
    format!("{} {} {}", d.day(), MONTHS[d.month0() as usize], d.year())
}

/// Creates every due reminder for all users and prunes old notifications.
/// Returns the notifications actually created (for push delivery).
pub async fn check(pool: &PgPool, today: NaiveDate) -> AppResult<Vec<Notification>> {
    let mut conn = pool.acquire().await?;
    // Keyed reminders stay: their key is what stops an unresolved overdue tax or
    // stuck DO from being sent again.
    sqlx::query(
        "DELETE FROM notifications WHERE dedupe_key IS NULL \
         AND created_at < now() - make_interval(days => $1)",
    )
    .bind(KEEP_DAYS)
    .execute(&mut *conn)
    .await?;
    let users = notifications::all_users_except(&mut conn, None).await?;
    let mut due: Vec<NewNotification> = vec![];

    let taxes: Vec<(i64, String, NaiveDate, i64, String)> = sqlx::query_as(
        "SELECT t.id, t.kind, t.due_date, v.id, v.plate FROM vehicle_taxes t \
         JOIN vehicles v ON v.id = t.vehicle_id \
         WHERE t.paid_date IS NULL AND t.due_date <= $1::date + 30",
    )
    .bind(today)
    .fetch_all(&mut *conn)
    .await?;
    for (id, kind, due_date, vid, plate) in taxes {
        let days = (due_date - today).num_days();
        let Some(stage) = tax_stage(days) else {
            continue;
        };
        let body = match stage {
            "overdue" => format!("sudah lewat {} hari", -days),
            "d0" => "jatuh tempo hari ini".to_string(),
            _ => format!(
                "jatuh tempo {days} hari lagi ({})",
                format_date_id(due_date)
            ),
        };
        due.push(NewNotification {
            kind: "tax_due",
            dedupe_key: Some(format!("tax:{id}:{stage}")),
            title: format!("Pajak {} {plate}", tax_label(&kind)),
            body,
            url: format!("/vehicles/{vid}"),
        });
    }

    let stuck: Vec<(i64, String, NaiveDate)> = sqlx::query_as(
        "SELECT o.id, o.number, o.date FROM delivery_orders o \
         WHERE o.status = 'berangkat' AND o.date < $1::date - $2::int \
           AND NOT EXISTS (SELECT 1 FROM receipts r WHERE r.do_id = o.id)",
    )
    .bind(today)
    .bind(STUCK_AFTER_DAYS as i32)
    .fetch_all(&mut *conn)
    .await?;
    for (id, number, date) in stuck {
        due.push(NewNotification {
            kind: "order_stuck",
            dedupe_key: Some(format!("order_stuck:{id}")),
            title: format!("{number} belum diterima"),
            body: format!(
                "Sudah {} hari berangkat, penerimaan belum dicatat",
                (today - date).num_days()
            ),
            url: format!("/orders/{id}"),
        });
    }

    for c in payments::receivables(pool, today).await?.customers {
        for o in c
            .orders
            .iter()
            .filter(|o| o.age_days >= RECEIVABLE_EVERY_DAYS)
        {
            let period = o.age_days / RECEIVABLE_EVERY_DAYS;
            due.push(NewNotification {
                kind: "receivable_old",
                dedupe_key: Some(format!("receivable:{}:{period}", o.order_id)),
                title: format!("Piutang {}", c.name),
                body: format!(
                    "{} sudah {} hari belum lunas: sisa {}",
                    o.number,
                    o.age_days,
                    format_rupiah(o.outstanding)
                ),
                url: format!("/orders/{}", o.order_id),
            });
        }
    }

    let mut created = vec![];
    for n in &due {
        created.extend(notifications::create_for(&mut conn, &users, n).await?);
    }
    Ok(created)
}
