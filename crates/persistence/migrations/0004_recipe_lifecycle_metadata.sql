-- KRE-043: lifecycle metadata additions. Prior migrations remain immutable.

ALTER TABLE recipes
    ADD COLUMN prep_time_minutes INTEGER
        CHECK (prep_time_minutes IS NULL OR
               (typeof(prep_time_minutes) = 'integer' AND prep_time_minutes BETWEEN 0 AND 4294967295));

ALTER TABLE recipes
    ADD COLUMN accessed_at TEXT
        CHECK (accessed_at IS NULL OR
               (typeof(accessed_at) = 'text' AND length(accessed_at) = 24 AND
                accessed_at GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z' AND
                CAST(substr(accessed_at, 1, 4) AS INTEGER) BETWEEN 1 AND 9999 AND
                CAST(substr(accessed_at, 6, 2) AS INTEGER) BETWEEN 1 AND 12 AND
                CAST(substr(accessed_at, 9, 2) AS INTEGER) BETWEEN 1 AND
                    CASE CAST(substr(accessed_at, 6, 2) AS INTEGER)
                        WHEN 2 THEN CASE
                            WHEN (CAST(substr(accessed_at, 1, 4) AS INTEGER) % 400 = 0)
                              OR (CAST(substr(accessed_at, 1, 4) AS INTEGER) % 4 = 0
                                  AND CAST(substr(accessed_at, 1, 4) AS INTEGER) % 100 <> 0)
                            THEN 29 ELSE 28 END
                        WHEN 4 THEN 30 WHEN 6 THEN 30 WHEN 9 THEN 30 WHEN 11 THEN 30
                        ELSE 31
                    END AND
                CAST(substr(accessed_at, 12, 2) AS INTEGER) BETWEEN 0 AND 23 AND
                CAST(substr(accessed_at, 15, 2) AS INTEGER) BETWEEN 0 AND 59 AND
                CAST(substr(accessed_at, 18, 2) AS INTEGER) BETWEEN 0 AND 59));

-- A detail-open event is metadata-only: it may update accessed_at without
-- incrementing the content revision or changing updated_at. Every other row
-- update must continue to advance the revision exactly once.
DROP TRIGGER recipes_revision_must_advance_once;
CREATE TRIGGER recipes_revision_must_advance_once
BEFORE UPDATE ON recipes
WHEN NEW.revision <> OLD.revision + 1
 AND NOT (
    NEW.revision = OLD.revision
    AND NEW.id IS OLD.id
    AND NEW.title IS OLD.title
    AND NEW.description IS OLD.description
    AND NEW.yield_type_id IS OLD.yield_type_id
    AND NEW.yield_amount_coefficient IS OLD.yield_amount_coefficient
    AND NEW.yield_amount_scale IS OLD.yield_amount_scale
    AND NEW.yield_unit_id IS OLD.yield_unit_id
    AND NEW.created_at IS OLD.created_at
    AND NEW.updated_at IS OLD.updated_at
    AND NEW.prep_time_minutes IS OLD.prep_time_minutes
 )
BEGIN
    SELECT RAISE(ABORT, 'recipe revision must advance exactly once except for accessed_at-only updates');
END;
