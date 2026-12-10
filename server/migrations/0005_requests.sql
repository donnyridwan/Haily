-- M4: one table for leave, permit/sick, overtime and reimbursement requests.

CREATE TABLE requests (
    id              INTEGER PRIMARY KEY,
    employee_id     INTEGER NOT NULL REFERENCES employees(id),
    kind            TEXT NOT NULL CHECK (kind IN ('leave', 'permit', 'overtime', 'reimbursement')),
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'approved', 'rejected', 'cancelled')),
    leave_type_id   INTEGER REFERENCES leave_types(id),
    start_date      TEXT NOT NULL,
    end_date        TEXT NOT NULL,
    days            INTEGER NOT NULL DEFAULT 0,
    start_min       INTEGER,
    end_min         INTEGER,
    amount          INTEGER,
    category_id     INTEGER REFERENCES reimbursement_categories(id),
    reason          TEXT NOT NULL DEFAULT '',
    attachment_path TEXT,
    attachment_name TEXT,
    over_quota      INTEGER NOT NULL DEFAULT 0,
    created_by      INTEGER REFERENCES users(id),
    on_behalf       INTEGER NOT NULL DEFAULT 0,
    decided_by      INTEGER REFERENCES users(id),
    decided_at      TEXT,
    decision_note   TEXT,
    paid_at         TEXT,
    paid_by         INTEGER REFERENCES users(id),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
) STRICT;
CREATE INDEX requests_employee ON requests(employee_id, status);
CREATE INDEX requests_status ON requests(status, created_at);
