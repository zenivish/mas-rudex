CREATE TABLE semesters (
    id TEXT PRIMARY KEY NOT NULL,
    label TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(label)) BETWEEN 1 AND 80),
    starts_on TEXT NOT NULL,
    ends_on TEXT NOT NULL CHECK (ends_on >= starts_on),
    time_zone TEXT NOT NULL CHECK(time_zone IN ('Asia/Jakarta','Asia/Makassar','Asia/Jayapura')),
    state TEXT NOT NULL CHECK(state IN ('active','planned','archived')),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
) STRICT;

CREATE UNIQUE INDEX one_active_semester ON semesters(state) WHERE state = 'active';

CREATE TABLE lecturers (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    email TEXT, phone TEXT, notes TEXT,
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;

CREATE TABLE rooms (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    building TEXT,
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE UNIQUE INDEX rooms_location ON rooms(lower(trim(name)),lower(trim(coalesce(building,''))));

CREATE TABLE courses (
    id TEXT PRIMARY KEY NOT NULL,
    semester_id TEXT NOT NULL REFERENCES semesters(id) ON DELETE RESTRICT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    code TEXT, section TEXT, credits INTEGER CHECK (credits > 0),
    created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX courses_by_semester ON courses(semester_id);
CREATE UNIQUE INDEX course_identity ON courses(
    semester_id, lower(trim(code)), lower(trim(coalesce(section,'')))
) WHERE code IS NOT NULL AND trim(code) <> '';

CREATE TABLE course_lecturers (
    course_id TEXT NOT NULL REFERENCES courses(id) ON DELETE RESTRICT,
    lecturer_id TEXT NOT NULL REFERENCES lecturers(id) ON DELETE RESTRICT,
    PRIMARY KEY (course_id, lecturer_id)
) STRICT;
CREATE INDEX courses_by_lecturer ON course_lecturers(lecturer_id);
