CREATE TABLE academic_events (
    semester_id TEXT NOT NULL REFERENCES semesters(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 120),
    starts_on TEXT NOT NULL,
    ends_on TEXT NOT NULL CHECK (ends_on >= starts_on),
    holiday INTEGER NOT NULL CHECK (holiday IN (0,1)),
    PRIMARY KEY (semester_id, title, starts_on)
) STRICT;
