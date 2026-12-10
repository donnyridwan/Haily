-- M3: shifts, weekly schedule, attendance.

CREATE TABLE shifts (
    id        INTEGER PRIMARY KEY,
    name      TEXT NOT NULL,
    start_min INTEGER NOT NULL,
    end_min   INTEGER NOT NULL, -- end <= start means the shift crosses midnight
    active    INTEGER NOT NULL DEFAULT 1
) STRICT;

-- One cell of the weekly table. shift_id NULL = day off (Libur).
CREATE TABLE shift_assignments (
    employee_id INTEGER NOT NULL REFERENCES employees(id),
    work_date   TEXT NOT NULL,
    shift_id    INTEGER REFERENCES shifts(id),
    PRIMARY KEY (employee_id, work_date)
) STRICT;

-- One row per employee per work day. The work day is the day the shift starts,
-- so clocking out after midnight still belongs to the previous day.
CREATE TABLE attendance (
    id              INTEGER PRIMARY KEY,
    employee_id     INTEGER NOT NULL REFERENCES employees(id),
    work_date       TEXT NOT NULL,
    shift_id        INTEGER REFERENCES shifts(id),
    sched_start_min INTEGER,
    sched_end_min   INTEGER,
    in_at           TEXT,
    in_photo        TEXT,
    in_lat          REAL,
    in_lng          REAL,
    in_accuracy_m   REAL,
    in_distance_m   REAL,
    in_flags        TEXT NOT NULL DEFAULT '', -- comma list: outside, no_location, low_accuracy, mock
    out_at          TEXT,
    out_photo       TEXT,
    out_lat         REAL,
    out_lng         REAL,
    out_accuracy_m  REAL,
    out_distance_m  REAL,
    out_flags       TEXT NOT NULL DEFAULT '',
    late_minutes    INTEGER NOT NULL DEFAULT 0,
    early_minutes   INTEGER NOT NULL DEFAULT 0,
    unexcused       INTEGER NOT NULL DEFAULT 0, -- Alfa, marked by an admin
    corrected       INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    UNIQUE (employee_id, work_date)
) STRICT;
CREATE INDEX attendance_date ON attendance(work_date);

CREATE TABLE attendance_corrections (
    id            INTEGER PRIMARY KEY,
    attendance_id INTEGER NOT NULL REFERENCES attendance(id),
    by_user       INTEGER REFERENCES users(id),
    reason        TEXT NOT NULL,
    before        TEXT NOT NULL,
    after         TEXT NOT NULL,
    at            TEXT NOT NULL
) STRICT;
