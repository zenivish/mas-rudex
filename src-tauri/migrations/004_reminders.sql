CREATE TABLE reminder_options (
    id INTEGER PRIMARY KEY CHECK (id=1),
    class_min INTEGER CHECK(class_min BETWEEN 0 AND 525600),
    task_min INTEGER CHECK(task_min BETWEEN 0 AND 525600),
    second_min INTEGER CHECK(second_min BETWEEN 0 AND 525600)
) STRICT;
INSERT INTO reminder_options VALUES(1,15,1440,60);

CREATE TABLE reminders (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT REFERENCES tasks(id) ON DELETE CASCADE,
    meeting_id TEXT REFERENCES meetings(id) ON DELETE CASCADE,
    lead_min INTEGER NOT NULL CHECK(lead_min BETWEEN 0 AND 525600),
    fire_at INTEGER NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('pending','sent','skipped','cancelled')),
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
    CHECK((task_id IS NULL) <> (meeting_id IS NULL)),
    UNIQUE(task_id,lead_min), UNIQUE(meeting_id,lead_min)
) STRICT;
CREATE INDEX reminders_by_time ON reminders(state,fire_at);

CREATE VIEW reminder_targets AS
SELECT t.id AS task_id, NULL AS meeting_id, t.due_at AS target, l.minutes AS lead_min
FROM tasks t JOIN courses c ON c.id=t.course_id JOIN semesters s ON s.id=c.semester_id
CROSS JOIN (SELECT task_min AS minutes FROM reminder_options UNION SELECT second_min FROM reminder_options) l
WHERE s.state='active' AND t.status NOT IN ('draft','submitted') AND t.due_at IS NOT NULL AND l.minutes IS NOT NULL
UNION ALL
SELECT NULL, m.id, m.starts_at, o.class_min
FROM meetings m JOIN courses c ON c.id=m.course_id JOIN semesters s ON s.id=c.semester_id
CROSS JOIN reminder_options o
WHERE s.state='active' AND m.state='scheduled' AND o.class_min IS NOT NULL;
