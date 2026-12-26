CREATE TABLE study_turns (
    id INTEGER PRIMARY KEY,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    question TEXT NOT NULL CHECK (length(trim(question)) BETWEEN 1 AND 1000),
    answer TEXT NOT NULL CHECK (length(trim(answer)) BETWEEN 1 AND 12000),
    checklist INTEGER NOT NULL CHECK (checklist IN (0,1)),
    created_at INTEGER NOT NULL
) STRICT;
CREATE INDEX study_by_task ON study_turns(task_id, id);
