-- Extracted from 5633c48 src/storage.rs
CREATE VIRTUAL TABLE article USING fts5(title,body,source); CREATE TABLE bookmark(id INTEGER PRIMARY KEY); CREATE TABLE recent(id INTEGER PRIMARY KEY, opened INTEGER); PRAGMA user_version=1;
