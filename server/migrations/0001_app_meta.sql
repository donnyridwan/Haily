-- Key/value facts about this installation (schema notes, app version seen at last start, ...).
CREATE TABLE app_meta (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
) STRICT;
