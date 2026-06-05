-- SpecForge BDD — schema inicial
-- Gestionado por el migration runner; schema_migrations se crea antes de aplicar este archivo

CREATE TABLE IF NOT EXISTS projects (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL,
    description         TEXT NOT NULL DEFAULT '',
    objective           TEXT NOT NULL DEFAULT '',
    scope               TEXT NOT NULL DEFAULT '',
    exclusions          TEXT NOT NULL DEFAULT '',
    specification_level TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS actors (
    id          TEXT PRIMARY KEY,
    project_id  TEXT NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    permissions TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS glossary_terms (
    id         TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    term       TEXT NOT NULL,
    definition TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS features (
    id              TEXT PRIMARY KEY,
    project_id      TEXT NOT NULL,
    code            TEXT NOT NULL,
    title           TEXT NOT NULL,
    description     TEXT NOT NULL DEFAULT '',
    actor_id        TEXT,
    expected_result TEXT NOT NULL DEFAULT '',
    status          TEXT NOT NULL DEFAULT 'Draft',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (actor_id)   REFERENCES actors(id)   ON DELETE SET NULL,
    UNIQUE (project_id, code)
);

CREATE TABLE IF NOT EXISTS business_rules (
    id              TEXT PRIMARY KEY,
    feature_id      TEXT NOT NULL,
    code            TEXT NOT NULL,
    title           TEXT NOT NULL,
    description     TEXT NOT NULL,
    formal_required INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'Draft',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    FOREIGN KEY (feature_id) REFERENCES features(id) ON DELETE CASCADE,
    UNIQUE (feature_id, code)
);

CREATE TABLE IF NOT EXISTS examples (
    id              TEXT PRIMARY KEY,
    rule_id         TEXT NOT NULL,
    kind            TEXT NOT NULL,
    title           TEXT NOT NULL,
    context         TEXT NOT NULL,
    action          TEXT NOT NULL,
    expected_result TEXT NOT NULL,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    FOREIGN KEY (rule_id) REFERENCES business_rules(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS scenarios (
    id                TEXT PRIMARY KEY,
    rule_id           TEXT NOT NULL,
    code              TEXT NOT NULL,
    title             TEXT NOT NULL,
    language          TEXT NOT NULL DEFAULT 'es',
    scenario_kind     TEXT NOT NULL,
    raw_gherkin       TEXT NOT NULL DEFAULT '',
    validation_status TEXT NOT NULL DEFAULT 'Draft',
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    FOREIGN KEY (rule_id) REFERENCES business_rules(id) ON DELETE CASCADE,
    UNIQUE (rule_id, code)
);

CREATE TABLE IF NOT EXISTS scenario_steps (
    id          TEXT PRIMARY KEY,
    scenario_id TEXT NOT NULL,
    step_order  INTEGER NOT NULL,
    keyword     TEXT NOT NULL,
    text        TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    FOREIGN KEY (scenario_id) REFERENCES scenarios(id) ON DELETE CASCADE,
    UNIQUE (scenario_id, step_order)
);

CREATE TABLE IF NOT EXISTS formal_schemas (
    id               TEXT PRIMARY KEY,
    rule_id          TEXT NOT NULL,
    code             TEXT NOT NULL,
    name             TEXT NOT NULL,
    schema_kind      TEXT NOT NULL,
    state_definition TEXT NOT NULL DEFAULT '',
    invariants       TEXT NOT NULL DEFAULT '',
    preconditions    TEXT NOT NULL DEFAULT '',
    postconditions   TEXT NOT NULL DEFAULT '',
    transitions      TEXT NOT NULL DEFAULT '',
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    FOREIGN KEY (rule_id) REFERENCES business_rules(id) ON DELETE CASCADE,
    UNIQUE (rule_id, code)
);

CREATE TABLE IF NOT EXISTS tdd_test_cases (
    id              TEXT PRIMARY KEY,
    scenario_id     TEXT NOT NULL,
    code            TEXT NOT NULL,
    title           TEXT NOT NULL,
    test_type       TEXT NOT NULL,
    component       TEXT NOT NULL DEFAULT '',
    given_text      TEXT NOT NULL DEFAULT '',
    when_text       TEXT NOT NULL DEFAULT '',
    then_text       TEXT NOT NULL DEFAULT '',
    execution_order INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    FOREIGN KEY (scenario_id) REFERENCES scenarios(id) ON DELETE CASCADE,
    UNIQUE (scenario_id, code)
);

CREATE TABLE IF NOT EXISTS validation_warnings (
    id          TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL,
    entity_id   TEXT NOT NULL,
    severity    TEXT NOT NULL,
    code        TEXT NOT NULL,
    message     TEXT NOT NULL,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS exports (
    id              TEXT PRIMARY KEY,
    project_id      TEXT NOT NULL,
    export_path     TEXT NOT NULL,
    exported_at     TEXT NOT NULL,
    project_version INTEGER NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_actors_project_id         ON actors(project_id);
CREATE INDEX IF NOT EXISTS idx_features_project_id       ON features(project_id);
CREATE INDEX IF NOT EXISTS idx_business_rules_feature_id ON business_rules(feature_id);
CREATE INDEX IF NOT EXISTS idx_examples_rule_id          ON examples(rule_id);
CREATE INDEX IF NOT EXISTS idx_scenarios_rule_id         ON scenarios(rule_id);
CREATE INDEX IF NOT EXISTS idx_scenario_steps_scenario   ON scenario_steps(scenario_id);
CREATE INDEX IF NOT EXISTS idx_formal_schemas_rule_id    ON formal_schemas(rule_id);
CREATE INDEX IF NOT EXISTS idx_tdd_test_cases_scenario   ON tdd_test_cases(scenario_id);
