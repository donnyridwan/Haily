-- M1: business, locations, work hours, accounts, employees, activity log.
-- Timestamps are RFC 3339 UTC text; dates are YYYY-MM-DD in the business time zone;
-- times of day are minutes after midnight. Money is integer Rupiah.

CREATE TABLE business (
    id                   INTEGER PRIMARY KEY CHECK (id = 1),
    name                 TEXT NOT NULL,
    logo_path            TEXT,
    timezone             TEXT NOT NULL DEFAULT 'Asia/Jakarta'
                         CHECK (timezone IN ('Asia/Jakarta', 'Asia/Makassar', 'Asia/Jayapura')),
    locale               TEXT NOT NULL DEFAULT 'id' CHECK (locale IN ('id', 'en')),
    grace_minutes        INTEGER NOT NULL DEFAULT 10,
    gps_accuracy_m       INTEGER NOT NULL DEFAULT 100,
    require_selfie       INTEGER NOT NULL DEFAULT 1,
    validate_location    INTEGER NOT NULL DEFAULT 1,
    photo_retention_days INTEGER NOT NULL DEFAULT 90, -- 0 = never delete
    default_leave_days   INTEGER NOT NULL DEFAULT 12,
    update_check         INTEGER NOT NULL DEFAULT 1,
    -- Setup steps 3-6: 0 = to do, 1 = done, 2 = skipped (still shown as a task on Home)
    step_location        INTEGER NOT NULL DEFAULT 0,
    step_hours           INTEGER NOT NULL DEFAULT 0,
    step_leave           INTEGER NOT NULL DEFAULT 0,
    step_employees       INTEGER NOT NULL DEFAULT 0,
    created_at           TEXT NOT NULL
) STRICT;

CREATE TABLE locations (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    address    TEXT NOT NULL DEFAULT '',
    lat        REAL,
    lng        REAL,
    radius_m   INTEGER NOT NULL DEFAULT 100,
    active     INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
) STRICT;

-- Default work hours per weekday (1 = Monday ... 7 = Sunday).
CREATE TABLE work_hours (
    weekday    INTEGER PRIMARY KEY CHECK (weekday BETWEEN 1 AND 7),
    is_workday INTEGER NOT NULL,
    start_min  INTEGER NOT NULL,
    end_min    INTEGER NOT NULL
) STRICT;

INSERT INTO work_hours (weekday, is_workday, start_min, end_min) VALUES
    (1, 1, 480, 1020), (2, 1, 480, 1020), (3, 1, 480, 1020), (4, 1, 480, 1020),
    (5, 1, 480, 1020), (6, 1, 480, 1020), (7, 0, 480, 1020);

CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    name          TEXT NOT NULL,
    phone         TEXT UNIQUE,
    email         TEXT UNIQUE COLLATE NOCASE,
    password_hash TEXT,
    is_admin      INTEGER NOT NULL DEFAULT 0,
    is_owner      INTEGER NOT NULL DEFAULT 0, -- first admin, cannot be demoted
    locale        TEXT CHECK (locale IN ('id', 'en')),
    theme         TEXT NOT NULL DEFAULT 'system' CHECK (theme IN ('light', 'dark', 'system')),
    active        INTEGER NOT NULL DEFAULT 1,
    created_at    TEXT NOT NULL
) STRICT;

CREATE TABLE sessions (
    token_hash   TEXT PRIMARY KEY,
    user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind         TEXT NOT NULL CHECK (kind IN ('cookie', 'bearer')),
    created_at   TEXT NOT NULL,
    last_seen_at TEXT NOT NULL,
    expires_at   TEXT NOT NULL,
    user_agent   TEXT
) STRICT;
CREATE INDEX sessions_user ON sessions(user_id);

-- Invite and password-reset links. Only the token hash is stored; the admin
-- makes a new link when the old one is lost.
CREATE TABLE account_links (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('invite', 'reset')),
    created_by INTEGER REFERENCES users(id),
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    used_at    TEXT
) STRICT;
CREATE INDEX account_links_user ON account_links(user_id, kind);

CREATE TABLE employees (
    id                  INTEGER PRIMARY KEY,
    user_id             INTEGER NOT NULL UNIQUE REFERENCES users(id),
    employee_no         TEXT,
    position            TEXT NOT NULL,
    location_id         INTEGER NOT NULL REFERENCES locations(id),
    employment_type     TEXT NOT NULL
                        CHECK (employment_type IN ('permanent', 'contract', 'daily', 'intern')),
    join_date           TEXT NOT NULL,
    birth_date          TEXT,
    address             TEXT,
    emergency_name      TEXT,
    emergency_phone     TEXT,
    bank_name           TEXT,
    bank_account        TEXT,
    bank_holder         TEXT,
    photo_path          TEXT,
    leave_quota         INTEGER, -- NULL = business default
    active              INTEGER NOT NULL DEFAULT 1,
    deactivated_at      TEXT,
    deactivation_reason TEXT,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
) STRICT;
CREATE INDEX employees_location ON employees(location_id);

-- Built-in rows have a code; their names come from the web app's i18n files.
CREATE TABLE leave_types (
    id             INTEGER PRIMARY KEY,
    code           TEXT UNIQUE,
    name           TEXT NOT NULL DEFAULT '',
    category       TEXT NOT NULL CHECK (category IN ('leave', 'permit', 'sick')),
    deducts_quota  INTEGER NOT NULL DEFAULT 0,
    needs_attachment INTEGER NOT NULL DEFAULT 0,
    active         INTEGER NOT NULL DEFAULT 1,
    sort           INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO leave_types (code, category, deducts_quota, sort) VALUES
    ('annual', 'leave', 1, 1), ('sick', 'sick', 0, 2), ('personal', 'permit', 0, 3);

CREATE TABLE reimbursement_categories (
    id     INTEGER PRIMARY KEY,
    code   TEXT UNIQUE,
    name   TEXT NOT NULL DEFAULT '',
    active INTEGER NOT NULL DEFAULT 1,
    sort   INTEGER NOT NULL DEFAULT 0
) STRICT;
INSERT INTO reimbursement_categories (code, sort) VALUES
    ('transport', 1), ('meal', 2), ('other', 3);

-- Append-only: the triggers below reject any UPDATE or DELETE.
CREATE TABLE activity_log (
    id          INTEGER PRIMARY KEY,
    at          TEXT NOT NULL,
    actor_id    INTEGER REFERENCES users(id),
    action      TEXT NOT NULL,
    target_type TEXT,
    target_id   INTEGER,
    details     TEXT NOT NULL DEFAULT '{}'
) STRICT;
CREATE INDEX activity_log_at ON activity_log(at);
CREATE TRIGGER activity_log_no_update BEFORE UPDATE ON activity_log
BEGIN SELECT RAISE(ABORT, 'activity_log is append-only'); END;
CREATE TRIGGER activity_log_no_delete BEFORE DELETE ON activity_log
BEGIN SELECT RAISE(ABORT, 'activity_log is append-only'); END;

CREATE TABLE notifications (
    id         INTEGER PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       TEXT NOT NULL,
    data       TEXT NOT NULL DEFAULT '{}',
    link       TEXT,
    created_at TEXT NOT NULL,
    read_at    TEXT
) STRICT;
CREATE INDEX notifications_user ON notifications(user_id, read_at);
