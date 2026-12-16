-- KRE-045: bounded star values and revision-aware rating edits.
-- Historical values outside 1..=5 are rejected, never clamped or rewritten.

CREATE TEMP TABLE rating_score_scale_guard (
    score INTEGER NOT NULL CHECK (typeof(score) = 'integer' AND score BETWEEN 1 AND 5)
);
INSERT INTO rating_score_scale_guard(score) SELECT score FROM rating_scores;
DROP TABLE rating_score_scale_guard;

CREATE TEMP TABLE rating_nonempty_guard (
    has_score INTEGER NOT NULL CHECK (has_score = 1)
);
INSERT INTO rating_nonempty_guard(has_score)
SELECT EXISTS(SELECT 1 FROM rating_scores WHERE rating_id = ratings.id)
FROM ratings;
DROP TABLE rating_nonempty_guard;

ALTER TABLE ratings
    ADD COLUMN updated_at TEXT NOT NULL DEFAULT '';
UPDATE ratings SET updated_at = created_at WHERE updated_at = '';

ALTER TABLE ratings
    ADD COLUMN revision INTEGER NOT NULL DEFAULT 1
        CHECK (typeof(revision) = 'integer' AND revision > 0);

ALTER TABLE rating_scores RENAME TO rating_scores_v4;

CREATE TABLE rating_scores (
    rating_id BLOB NOT NULL,
    criterion_id BLOB NOT NULL,
    score INTEGER NOT NULL CHECK (typeof(score) = 'integer' AND score BETWEEN 1 AND 5),
    PRIMARY KEY (rating_id, criterion_id),
    FOREIGN KEY (rating_id) REFERENCES ratings(id) ON DELETE CASCADE,
    FOREIGN KEY (criterion_id) REFERENCES rating_criteria(id) ON DELETE RESTRICT
) WITHOUT ROWID;

INSERT INTO rating_scores(rating_id, criterion_id, score)
SELECT rating_id, criterion_id, score FROM rating_scores_v4;
DROP TABLE rating_scores_v4;
CREATE INDEX idx_rating_scores_criterion ON rating_scores(criterion_id);

CREATE TRIGGER ratings_revision_must_advance_once
BEFORE UPDATE ON ratings
WHEN NEW.revision <> OLD.revision + 1
BEGIN
    SELECT RAISE(ABORT, 'rating revision must advance exactly once on update');
END;

CREATE TRIGGER ratings_created_at_is_immutable
BEFORE UPDATE OF created_at ON ratings
WHEN NEW.created_at IS NOT OLD.created_at
BEGIN
    SELECT RAISE(ABORT, 'rating created_at is immutable');
END;

CREATE TRIGGER ratings_updated_at_shape_insert
BEFORE INSERT ON ratings
WHEN length(NEW.updated_at) <> 24
  OR NEW.updated_at NOT GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'
BEGIN
    SELECT RAISE(ABORT, 'rating updated_at must be a UTC timestamp with milliseconds');
END;

CREATE TRIGGER ratings_updated_at_shape_update
BEFORE UPDATE OF updated_at ON ratings
WHEN length(NEW.updated_at) <> 24
  OR NEW.updated_at NOT GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'
BEGIN
    SELECT RAISE(ABORT, 'rating updated_at must be a UTC timestamp with milliseconds');
END;

-- The repository allocates IDs transactionally using the shared id_sequences table.
-- Existing rows are scanned by the allocator before the first value is issued.
