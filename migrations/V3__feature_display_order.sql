-- V3: add display_order to features so the user can reorder + edit
-- via the UI. Backfill with rowid so existing rows keep their current
-- visual order; new rows default to 0 (and the app assigns the next
-- value on create).

ALTER TABLE features
    ADD COLUMN display_order INTEGER NOT NULL DEFAULT 0;

-- Backfill: one per project in insertion order, starting at 1.
UPDATE features
   SET display_order = (
       SELECT COUNT(*)
         FROM features AS f2
        WHERE f2.project_id = features.project_id
          AND f2.rowid <= features.rowid
   );

CREATE INDEX IF NOT EXISTS idx_features_project_order
    ON features(project_id, display_order);
