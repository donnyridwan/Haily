-- Who answered a survey, with no time and no row order: for anonymous
-- surveys, nothing may line a participant up with a response.
CREATE TABLE survey_participants_new (
    survey_id INTEGER NOT NULL REFERENCES surveys(id) ON DELETE CASCADE,
    user_id   INTEGER NOT NULL REFERENCES users(id),
    PRIMARY KEY (survey_id, user_id)
) STRICT, WITHOUT ROWID;
INSERT INTO survey_participants_new (survey_id, user_id)
    SELECT survey_id, user_id FROM survey_participants;
DROP TABLE survey_participants;
ALTER TABLE survey_participants_new RENAME TO survey_participants;
