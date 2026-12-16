-- KRE-046: indexed literal substring search over recipe titles and instructions.
-- The content table has an integer rowid for FTS5; domain IDs remain 8-byte BLOBs.
CREATE TABLE recipe_search_documents (
    rowid INTEGER PRIMARY KEY,
    recipe_id BLOB NOT NULL UNIQUE,
    title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    FOREIGN KEY (recipe_id) REFERENCES recipes(id) ON DELETE CASCADE
);

CREATE VIRTUAL TABLE recipe_search_fts USING fts5(
    title,
    instructions,
    content='recipe_search_documents',
    content_rowid='rowid',
    tokenize='trigram'
);

INSERT INTO recipe_search_documents(recipe_id, title, instructions)
SELECT r.id, r.title,
       COALESCE((SELECT group_concat(ordered.instruction, ' ') FROM (
                   SELECT s.instruction FROM instruction_steps s
                   WHERE s.recipe_id = r.id ORDER BY s.position
                 ) ordered), '')
FROM recipes r;
INSERT INTO recipe_search_fts(recipe_search_fts) VALUES ('rebuild');

CREATE TRIGGER recipe_search_documents_insert
AFTER INSERT ON recipe_search_documents BEGIN
    INSERT INTO recipe_search_fts(rowid, title, instructions)
    VALUES (NEW.rowid, NEW.title, NEW.instructions);
END;

CREATE TRIGGER recipe_search_documents_delete
AFTER DELETE ON recipe_search_documents BEGIN
    INSERT INTO recipe_search_fts(recipe_search_fts, rowid, title, instructions)
    VALUES ('delete', OLD.rowid, OLD.title, OLD.instructions);
END;

CREATE TRIGGER recipe_search_documents_update
AFTER UPDATE OF title, instructions ON recipe_search_documents BEGIN
    INSERT INTO recipe_search_fts(recipe_search_fts, rowid, title, instructions)
    VALUES ('delete', OLD.rowid, OLD.title, OLD.instructions);
    INSERT INTO recipe_search_fts(rowid, title, instructions)
    VALUES (NEW.rowid, NEW.title, NEW.instructions);
END;

CREATE TRIGGER recipe_search_recipe_insert
AFTER INSERT ON recipes BEGIN
    INSERT INTO recipe_search_documents(recipe_id, title, instructions)
    VALUES (NEW.id, NEW.title, '');
END;

CREATE TRIGGER recipe_search_recipe_title_update
AFTER UPDATE OF title ON recipes BEGIN
    UPDATE recipe_search_documents SET title = NEW.title WHERE recipe_id = NEW.id;
END;

CREATE TRIGGER recipe_search_step_insert
AFTER INSERT ON instruction_steps BEGIN
    INSERT INTO recipe_search_documents(recipe_id, title, instructions)
    SELECT r.id, r.title,
           COALESCE((SELECT group_concat(ordered.instruction, ' ') FROM (
                       SELECT s.instruction FROM instruction_steps s
                       WHERE s.recipe_id = r.id ORDER BY s.position
                     ) ordered), '')
    FROM recipes r WHERE r.id = NEW.recipe_id
    ON CONFLICT(recipe_id) DO UPDATE SET
        title = excluded.title, instructions = excluded.instructions;
END;

CREATE TRIGGER recipe_search_step_update
AFTER UPDATE OF instruction, recipe_id, position ON instruction_steps BEGIN
    INSERT INTO recipe_search_documents(recipe_id, title, instructions)
    SELECT r.id, r.title,
           COALESCE((SELECT group_concat(ordered.instruction, ' ') FROM (
                       SELECT s.instruction FROM instruction_steps s
                       WHERE s.recipe_id = r.id ORDER BY s.position
                     ) ordered), '')
    FROM recipes r WHERE r.id = OLD.recipe_id
    ON CONFLICT(recipe_id) DO UPDATE SET
        title = excluded.title, instructions = excluded.instructions;
    INSERT INTO recipe_search_documents(recipe_id, title, instructions)
    SELECT r.id, r.title,
           COALESCE((SELECT group_concat(ordered.instruction, ' ') FROM (
                       SELECT s.instruction FROM instruction_steps s
                       WHERE s.recipe_id = r.id ORDER BY s.position
                     ) ordered), '')
    FROM recipes r WHERE r.id = NEW.recipe_id
    ON CONFLICT(recipe_id) DO UPDATE SET
        title = excluded.title, instructions = excluded.instructions;
END;

CREATE TRIGGER recipe_search_step_delete
AFTER DELETE ON instruction_steps BEGIN
    INSERT INTO recipe_search_documents(recipe_id, title, instructions)
    SELECT r.id, r.title,
           COALESCE((SELECT group_concat(ordered.instruction, ' ') FROM (
                       SELECT s.instruction FROM instruction_steps s
                       WHERE s.recipe_id = r.id ORDER BY s.position
                     ) ordered), '')
    FROM recipes r WHERE r.id = OLD.recipe_id
    ON CONFLICT(recipe_id) DO UPDATE SET
        title = excluded.title, instructions = excluded.instructions;
END;
