-- Extracted from v0.5.0 src/storage.rs
CREATE TABLE IF NOT EXISTS provider_cache(key TEXT PRIMARY KEY,value TEXT NOT NULL);
                CREATE TABLE IF NOT EXISTS quantum_intent(digest TEXT NOT NULL,tag TEXT PRIMARY KEY,instance TEXT NOT NULL,backend TEXT NOT NULL,job TEXT UNIQUE,state TEXT NOT NULL,preparation TEXT NOT NULL,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
                CREATE UNIQUE INDEX IF NOT EXISTS pending_quantum_digest ON quantum_intent(digest) WHERE state NOT IN ('DONE','ERROR','CANCELLED','CANCELED','FAILED','COMPLETED');
                PRAGMA user_version=5;
