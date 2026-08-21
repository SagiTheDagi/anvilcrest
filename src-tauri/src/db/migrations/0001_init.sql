CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    current_stage TEXT NOT NULL DEFAULT 'discovery'
);

CREATE TABLE messages (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    stage TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX idx_messages_project ON messages(project_id, created_at);
