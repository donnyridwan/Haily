-- M5: manual payroll. Take-home = base + sum(allowances) - sum(deductions).

CREATE TABLE payroll_periods (
    id           INTEGER PRIMARY KEY,
    year         INTEGER NOT NULL,
    month        INTEGER NOT NULL CHECK (month BETWEEN 1 AND 12),
    status       TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published')),
    published_at TEXT,
    published_by INTEGER REFERENCES users(id),
    reopened_at  TEXT,
    reopened_by  INTEGER REFERENCES users(id),
    created_at   TEXT NOT NULL,
    UNIQUE (year, month)
) STRICT;

CREATE TABLE payroll_items (
    id          INTEGER PRIMARY KEY,
    period_id   INTEGER NOT NULL REFERENCES payroll_periods(id) ON DELETE CASCADE,
    employee_id INTEGER NOT NULL REFERENCES employees(id),
    base_salary INTEGER NOT NULL DEFAULT 0,
    allowances  TEXT NOT NULL DEFAULT '[]', -- [{"label": "...", "amount": 0}]
    deductions  TEXT NOT NULL DEFAULT '[]',
    take_home   INTEGER NOT NULL DEFAULT 0,
    note        TEXT NOT NULL DEFAULT '',
    updated_at  TEXT NOT NULL,
    UNIQUE (period_id, employee_id)
) STRICT;
