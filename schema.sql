BEGIN;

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

ALTER TABLE turns ENABLE ROW LEVEL SECURITY;
ALTER TABLE follow_ups ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS turns_owner_isolation ON turns;
CREATE POLICY turns_owner_isolation ON turns
    USING (
        current_setting('app.owner_hash', true) IS NOT NULL
        AND owner_hash = decode(current_setting('app.owner_hash', true), 'hex')
    )
    WITH CHECK (
        current_setting('app.owner_hash', true) IS NOT NULL
        AND owner_hash = decode(current_setting('app.owner_hash', true), 'hex')
    );

DROP POLICY IF EXISTS follow_ups_owner_isolation ON follow_ups;
CREATE POLICY follow_ups_owner_isolation ON follow_ups
    USING (
        current_setting('app.owner_hash', true) IS NOT NULL
        AND owner_hash = decode(current_setting('app.owner_hash', true), 'hex')
    )
    WITH CHECK (
        current_setting('app.owner_hash', true) IS NOT NULL
        AND owner_hash = decode(current_setting('app.owner_hash', true), 'hex')
    );

REVOKE ALL ON turns FROM PUBLIC;
REVOKE ALL ON follow_ups FROM PUBLIC;

COMMIT;
