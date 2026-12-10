-- M2: documents & contracts, warning letters (SP).

CREATE TABLE documents (
    id             INTEGER PRIMARY KEY,
    employee_id    INTEGER NOT NULL REFERENCES employees(id),
    doc_type       TEXT NOT NULL CHECK (doc_type IN ('id_card', 'diploma', 'contract', 'family_card', 'tax_id', 'other')),
    title          TEXT NOT NULL DEFAULT '',
    note           TEXT NOT NULL DEFAULT '',
    file_path      TEXT NOT NULL,
    file_name      TEXT NOT NULL,
    mime           TEXT NOT NULL,
    size           INTEGER NOT NULL,
    contract_start TEXT,
    contract_end   TEXT,
    uploaded_by    INTEGER REFERENCES users(id),
    created_at     TEXT NOT NULL
) STRICT;
CREATE INDEX documents_employee ON documents(employee_id);

CREATE TABLE warnings (
    id          INTEGER PRIMARY KEY,
    employee_id INTEGER NOT NULL REFERENCES employees(id),
    level       INTEGER NOT NULL CHECK (level BETWEEN 1 AND 3),
    issued_on   TEXT NOT NULL,
    valid_until TEXT NOT NULL,
    reason      TEXT NOT NULL,
    file_path   TEXT,
    file_name   TEXT,
    issued_by   INTEGER REFERENCES users(id),
    created_at  TEXT NOT NULL
) STRICT;
CREATE INDEX warnings_employee ON warnings(employee_id);
