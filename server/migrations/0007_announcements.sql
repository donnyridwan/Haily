-- M6: announcements to everyone or to one location.

CREATE TABLE announcements (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL,
    body            TEXT NOT NULL,
    location_id     INTEGER REFERENCES locations(id), -- NULL = everyone
    attachment_path TEXT,
    attachment_name TEXT,
    author_id       INTEGER REFERENCES users(id),
    created_at      TEXT NOT NULL
) STRICT;

CREATE TABLE announcement_reads (
    announcement_id INTEGER NOT NULL REFERENCES announcements(id) ON DELETE CASCADE,
    user_id         INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    read_at         TEXT NOT NULL,
    PRIMARY KEY (announcement_id, user_id)
) STRICT;
