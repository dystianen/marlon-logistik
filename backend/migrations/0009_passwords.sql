-- Login with email + password (replaces Google sign-in).
-- NULL = no password yet; such a user gets INITIAL_PASSWORD on startup or cannot sign in.
ALTER TABLE users ADD COLUMN password_hash TEXT;
