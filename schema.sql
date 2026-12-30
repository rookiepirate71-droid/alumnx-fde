BEGIN;

-- =============================================================================
-- Alumnx FDE schema (Neon Postgres 18)
-- Multi-tenant isolation: FORCE ROW LEVEL SECURITY on every tenant-scoped
-- table + fail-closed USING/WITH CHECK policies. The app sets the
-- transaction-local setting `app.owner_hash` (hex, 64 chars) right after it
-- begins a transaction; if the setting is missing or empty, NULLIF(...) yields
-- NULL, and `owner_hash = decode(NULL, 'hex')` matches zero rows while
-- INSERT/UPDATE rows are rejected — so any query that forgot set_config can
-- never read or write tenant data. Table owner is NOT exempt (FORCE RLS).
-- =============================================================================

CREATE TABLE IF NOT EXISTS turns (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    thread uuid NOT NULL,
    owner_hash bytea NOT NULL,
    auth_user_id text,
    created timestamptz NOT NULL DEFAULT now(),
    category text NOT NULL DEFAULT 'General',
    question_enc bytea NOT NULL,
    reply_enc bytea NOT NULL,
    feedback text CHECK (feedback IN ('happy','neutral','unhappy')),
    sentiment text CHECK (sentiment IN ('happy','neutral','unhappy')),
    stages jsonb NOT NULL CHECK (jsonb_typeof(stages) = 'array'),
    elapsed_ms integer NOT NULL CHECK (elapsed_ms >= 0)
);

CREATE INDEX IF NOT EXISTS turns_history ON turns(owner_hash, thread, created DESC);
CREATE INDEX IF NOT EXISTS turns_recent ON turns(owner_hash, created DESC);
CREATE INDEX IF NOT EXISTS turns_auth_user ON turns(auth_user_id, created DESC) WHERE auth_user_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS follow_ups (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_hash bytea NOT NULL,
    auth_user_id text,
    email_enc bytea NOT NULL,
    topic_enc bytea NOT NULL,
    channel text NOT NULL DEFAULT 'neon_auth_email' CHECK (channel IN ('neon_auth_email','digest_queue')),
    status text NOT NULL DEFAULT 'subscribed' CHECK (status IN ('subscribed','sent','cancelled')),
    created timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS follow_ups_owner ON follow_ups(owner_hash, created DESC);

-- Dedicated encrypted user-supplied API keys table (AES-256-GCM + owner_hash AAD + RLS)
CREATE TABLE IF NOT EXISTS user_api_keys (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_hash bytea NOT NULL,
    auth_user_id text,
    provider text NOT NULL CHECK (provider IN ('gemini','openai','alumnx_mcp','context_dev','exa','custom_mcp')),
    label text NOT NULL DEFAULT 'Default' CHECK (char_length(label) BETWEEN 1 AND 64),
    secret_enc bytea NOT NULL,
    key_hint text NOT NULL CHECK (char_length(key_hint) BETWEEN 4 AND 32),
    endpoint_url text,
    enabled boolean NOT NULL DEFAULT true,
    created timestamptz NOT NULL DEFAULT now(),
    updated timestamptz NOT NULL DEFAULT now(),
    UNIQUE (owner_hash, provider, label)
);

CREATE INDEX IF NOT EXISTS user_api_keys_owner ON user_api_keys(owner_hash, provider);

-- Live & historical API monitoring / rate-limit / cost telemetry audit table
CREATE TABLE IF NOT EXISTS api_events (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_hash bytea NOT NULL,
    created timestamptz NOT NULL DEFAULT now(),
    route text NOT NULL,
    method text NOT NULL,
    status smallint NOT NULL,
    latency_ms integer NOT NULL CHECK (latency_ms >= 0),
    provider text,
    model text,
    fallback_used boolean NOT NULL DEFAULT false,
    input_tokens integer NOT NULL DEFAULT 0 CHECK (input_tokens >= 0),
    output_tokens integer NOT NULL DEFAULT 0 CHECK (output_tokens >= 0),
    nano_usd bigint NOT NULL DEFAULT 0 CHECK (nano_usd >= 0)
);

CREATE INDEX IF NOT EXISTS api_events_owner_recent ON api_events(owner_hash, created DESC);

-- -----------------------------------------------------------------------------
-- Row-Level Security: ENABLE + FORCE (table owner IS subject to policies).
-- -----------------------------------------------------------------------------
ALTER TABLE turns ENABLE ROW LEVEL SECURITY;
ALTER TABLE turns FORCE ROW LEVEL SECURITY;
ALTER TABLE follow_ups ENABLE ROW LEVEL SECURITY;
ALTER TABLE follow_ups FORCE ROW LEVEL SECURITY;
ALTER TABLE user_api_keys ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_api_keys FORCE ROW LEVEL SECURITY;
ALTER TABLE api_events ENABLE ROW LEVEL SECURITY;
ALTER TABLE api_events FORCE ROW LEVEL SECURITY;

-- Fail-closed: NULLIF(current_setting('app.owner_hash', true), '') is NULL when
-- the setting is unset or empty; decode(NULL, 'hex') is NULL and no row matches.
DROP POLICY IF EXISTS turns_owner_isolation ON turns;
CREATE POLICY turns_owner_isolation ON turns
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );

DROP POLICY IF EXISTS follow_ups_owner_isolation ON follow_ups;
CREATE POLICY follow_ups_owner_isolation ON follow_ups
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );

DROP POLICY IF EXISTS user_api_keys_owner_isolation ON user_api_keys;
CREATE POLICY user_api_keys_owner_isolation ON user_api_keys
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );

DROP POLICY IF EXISTS api_events_owner_isolation ON api_events;
CREATE POLICY api_events_owner_isolation ON api_events
    USING ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') )
    WITH CHECK ( owner_hash = decode(NULLIF(current_setting('app.owner_hash', true), ''), 'hex') );

REVOKE ALL ON turns FROM PUBLIC;
REVOKE ALL ON follow_ups FROM PUBLIC;
REVOKE ALL ON user_api_keys FROM PUBLIC;
REVOKE ALL ON api_events FROM PUBLIC;

COMMIT;
