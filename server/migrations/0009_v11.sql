-- v1.1: holidays, correction & profile-change requests, probation, offboarding,
-- asset records, company policies, surveys.

-- New request kinds need a new CHECK, which SQLite can only change by rebuilding.
CREATE TABLE requests_new (
    id              INTEGER PRIMARY KEY,
    employee_id     INTEGER NOT NULL REFERENCES employees(id),
    kind            TEXT NOT NULL CHECK (kind IN ('leave', 'permit', 'overtime', 'reimbursement', 'correction', 'profile')),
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
    updated_at      TEXT NOT NULL,
    payload         TEXT -- JSON: correction details or profile changes
) STRICT;
INSERT INTO requests_new (id, employee_id, kind, status, leave_type_id, start_date, end_date, days,
    start_min, end_min, amount, category_id, reason, attachment_path, attachment_name, over_quota,
    created_by, on_behalf, decided_by, decided_at, decision_note, paid_at, paid_by, created_at, updated_at)
SELECT id, employee_id, kind, status, leave_type_id, start_date, end_date, days,
    start_min, end_min, amount, category_id, reason, attachment_path, attachment_name, over_quota,
    created_by, on_behalf, decided_by, decided_at, decision_note, paid_at, paid_by, created_at, updated_at
FROM requests;
DROP TABLE requests;
ALTER TABLE requests_new RENAME TO requests;
CREATE INDEX requests_employee ON requests(employee_id, status);
CREATE INDEX requests_status ON requests(status, created_at);

ALTER TABLE employees ADD COLUMN probation_end TEXT;
ALTER TABLE employees ADD COLUMN exit_date TEXT;
ALTER TABLE employees ADD COLUMN exit_reason TEXT
    CHECK (exit_reason IN ('resigned', 'contract_end', 'dismissed', 'other'));
ALTER TABLE employees ADD COLUMN exit_note TEXT;

CREATE TABLE holidays (
    id          INTEGER PRIMARY KEY,
    date        TEXT NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('national', 'collective', 'business')),
    location_id INTEGER REFERENCES locations(id), -- NULL = every location
    observed    INTEGER NOT NULL DEFAULT 1,
    created_at  TEXT NOT NULL
) STRICT;
CREATE UNIQUE INDEX holidays_unique ON holidays(date, name, ifnull(location_id, 0));

CREATE TABLE assets (
    id          INTEGER PRIMARY KEY,
    employee_id INTEGER NOT NULL REFERENCES employees(id),
    name        TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    handed_on   TEXT NOT NULL,
    returned_on TEXT,
    created_by  INTEGER REFERENCES users(id),
    created_at  TEXT NOT NULL
) STRICT;
CREATE INDEX assets_employee ON assets(employee_id);

CREATE TABLE policies (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL,
    body            TEXT NOT NULL,
    location_id     INTEGER REFERENCES locations(id), -- NULL = everyone
    attachment_path TEXT,
    attachment_name TEXT,
    version         INTEGER NOT NULL DEFAULT 1,
    author_id       INTEGER REFERENCES users(id),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
) STRICT;

CREATE TABLE policy_acks (
    policy_id INTEGER NOT NULL REFERENCES policies(id) ON DELETE CASCADE,
    user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    version   INTEGER NOT NULL,
    acked_at  TEXT NOT NULL,
    PRIMARY KEY (policy_id, user_id)
) STRICT;

CREATE TABLE surveys (
    id          INTEGER PRIMARY KEY,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    location_id INTEGER REFERENCES locations(id), -- NULL = everyone
    anonymous   INTEGER NOT NULL DEFAULT 0,
    status      TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'open', 'closed')),
    closes_on   TEXT,
    created_by  INTEGER REFERENCES users(id),
    created_at  TEXT NOT NULL,
    opened_at   TEXT,
    closed_at   TEXT
) STRICT;

CREATE TABLE survey_questions (
    id        INTEGER PRIMARY KEY,
    survey_id INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    position  INTEGER NOT NULL,
    kind      TEXT NOT NULL CHECK (kind IN ('choice', 'text', 'scale')),
    prompt    TEXT NOT NULL,
    options   TEXT NOT NULL DEFAULT '[]', -- JSON array, choice only
    required  INTEGER NOT NULL DEFAULT 1
) STRICT;
CREATE INDEX survey_questions_survey ON survey_questions(survey_id, position);

-- Anonymous surveys store responses without a user; who answered lives in survey_participants.
CREATE TABLE survey_responses (
    id           INTEGER PRIMARY KEY,
    survey_id    INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    user_id      INTEGER REFERENCES users(id),
    submitted_at TEXT NOT NULL
) STRICT;

CREATE TABLE survey_answers (
    response_id INTEGER NOT NULL REFERENCES survey_responses(id) ON DELETE CASCADE,
    question_id INTEGER NOT NULL REFERENCES survey_questions(id) ON DELETE CASCADE,
    value       TEXT NOT NULL
) STRICT;
CREATE INDEX survey_answers_question ON survey_answers(question_id);

CREATE TABLE survey_participants (
    survey_id    INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    user_id      INTEGER NOT NULL REFERENCES users(id),
    submitted_at TEXT NOT NULL,
    PRIMARY KEY (survey_id, user_id)
) STRICT;
