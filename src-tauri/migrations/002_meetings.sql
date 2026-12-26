CREATE TABLE meetings (
    id TEXT PRIMARY KEY NOT NULL,
    course_id TEXT NOT NULL REFERENCES courses(id) ON DELETE RESTRICT,
    room_id TEXT REFERENCES rooms(id) ON DELETE RESTRICT,
    kind TEXT NOT NULL CHECK (kind IN ('lecture','lab','midterm','final','makeup')),
    series_id TEXT,
    slot_date TEXT NOT NULL,
    starts_at INTEGER NOT NULL,
    ends_at INTEGER NOT NULL CHECK (ends_at > starts_at),
    state TEXT NOT NULL CHECK (state IN ('scheduled','cancelled')),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(series_id,slot_date)
) STRICT;

CREATE INDEX meetings_by_course ON meetings(course_id,starts_at);
CREATE INDEX meetings_by_room ON meetings(room_id);
CREATE INDEX meetings_by_state ON meetings(state,starts_at);
