-- Extracted from phase-2-baseline-0.2.0 src/storage.rs
CREATE TABLE IF NOT EXISTS research_bookmark(id INTEGER PRIMARY KEY REFERENCES research(id)); PRAGMA user_version=4;
