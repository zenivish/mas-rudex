CREATE TABLE tasks (
    id TEXT PRIMARY KEY NOT NULL,
    course_id TEXT REFERENCES courses(id) ON DELETE RESTRICT,
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 200),
    description TEXT, requirements TEXT, submission_url TEXT,
    work_type TEXT CHECK (work_type IN ('individual','group')),
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low','normal','high')),
    status TEXT NOT NULL CHECK (status IN ('draft','todo','doing','review','ready','submitted')),
    due_at INTEGER,
    submitted_at INTEGER,
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
    CHECK (course_id IS NOT NULL OR (status='draft' AND due_at IS NULL)),
    CHECK ((status='submitted') = (submitted_at IS NOT NULL))
) STRICT;
CREATE INDEX tasks_by_course ON tasks(course_id,status);
CREATE INDEX tasks_by_deadline ON tasks(due_at);

CREATE TABLE checklist_items (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    label TEXT NOT NULL CHECK (length(trim(label)) BETWEEN 1 AND 200),
    position INTEGER NOT NULL CHECK (position>=0),
    is_done INTEGER NOT NULL CHECK (is_done IN (0,1)),
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
    UNIQUE(task_id,position)
) STRICT;
