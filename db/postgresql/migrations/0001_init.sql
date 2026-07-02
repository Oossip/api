CREATE TABLE IF NOT EXISTS users  (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    user_id UUID NOT NULL UNIQUE,
    avatar_url TEXT,
    lastname TEXT NOT NULL,
    firstname TEXT NOT NULL,

    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_accounts_user
        FOREIGN KEY (user_id)
        REFERENCES users(id)
        ON DELETE CASCADE
);


CREATE TABLE IF NOT EXISTS roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

--- Subscription Module (Plan, Subscription, payment, credit, credit transaction, etc...)
CREATE TABLE IF NOT EXISTS plans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    monthly_price_cents INTEGER NOT NULL CHECK (monthly_price_cents >= 0),
    monthly_credits INTEGER NOT NULL CHECK (monthly_credits >= 0),
    lookup_key TEXT NOT NULL UNIQUE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TYPE subscription_status AS ENUM (
    'pending_payment',
    'pending',
    'active',
    'past_due',
    'canceled',
    'paused',
    'trialing'
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id UUID NOT NULL REFERENCES accounts(id),
    plan_id UUID NOT NULL REFERENCES plans(id),
    status subscription_status NOT NULL,
    current_period_start TIMESTAMPTZ NOT NULL,
    current_period_end TIMESTAMPTZ NOT NULL,
    cancel_at_period_end BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TYPE payment_status AS ENUM (
    'pending',
    'succeeded',
    'failed',
    'refunded',
    'canceled'
);

CREATE TABLE IF NOT EXISTS payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id UUID NOT NULL REFERENCES accounts(id),
    subscription_id UUID REFERENCES subscriptions(id),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    currency TEXT NOT NULL DEFAULT 'USD',
    credits_granted INTEGER NOT NULL CHECK (credits_granted > 0), --- Typically be used when no subscription
    provider TEXT NOT NULL, -- stripe, paypal, etc
    provider_payment_id TEXT NOT NULL UNIQUE,
    status payment_status NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS credit_wallets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    account_id UUID NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE CASCADE,
    balance INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);


CREATE TYPE credit_tx_type AS ENUM (
    'purchase',   -- payment → credits
    'consume',    -- user action
    'refund',
    'adjustment'
);

CREATE TABLE IF NOT EXISTS credit_wallet_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    wallet_id UUID NOT NULL REFERENCES credit_wallets(id),

    amount INTEGER NOT NULL,
    tx_type credit_tx_type NOT NULL,

    reference_id UUID, -- payment_id, job_id, etc
    reference_notes TEXT,
    reference_json TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT credit_amount_sign CHECK (
        (tx_type IN ('purchase','refund','adjustment') AND amount > 0)
        OR
        (tx_type = 'consume' AND amount < 0)
    )
);
--- [END]


--- [START] Operation, Tasks (data compute)
CREATE TABLE operations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    name TEXT NOT NULL,
    description TEXT NOT NULL,

    lookup_key TEXT NOT NULL UNIQUE,

    cost INTEGER NOT NULL CHECK (cost >= 0),

    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TYPE operation_task_status AS ENUM (
    'pending',
    'processing',
    'succeeded',
    'failed'
);

CREATE TABLE operation_tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    operation_id UUID NOT NULL REFERENCES operations(id),

    result_id UUID NULL,

    cost INTEGER NOT NULL CHECK (cost >= 0),

    payload JSONB NOT NULL DEFAULT '{}'::jsonb,

    status operation_task_status NOT NULL DEFAULT 'pending',

    claimed_at TIMESTAMPTZ NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TYPE operation_task_run_status AS ENUM (
    'pending',
    'succeeded',
    'failed'
);

CREATE TABLE operation_task_runs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    operation_id UUID NOT NULL REFERENCES operations(id),
    task_id UUID NOT NULL REFERENCES operation_tasks(id) ON DELETE CASCADE,

    payload JSONB NOT NULL DEFAULT '{}'::jsonb,

    status operation_task_run_status NOT NULL DEFAULT 'pending',

    message TEXT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);


CREATE TABLE operation_task_results (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),

    account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    task_id UUID NOT NULL REFERENCES operation_tasks(id) ON DELETE CASCADE,
    task_run_id UUID NOT NULL REFERENCES operation_task_runs(id) ON DELETE CASCADE,

    data JSONB NOT NULL,

    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

--- [END]

--- ##############################
--- COnstraints & Indexex
--- ########################
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_accounts_user_id ON accounts(user_id);

CREATE INDEX IF NOT EXISTS idx_user_roles_user_id ON user_roles(user_id);
CREATE INDEX IF NOT EXISTS idx_user_roles_role_id ON user_roles(role_id);

CREATE INDEX idx_subscriptions_account ON subscriptions(account_id);
CREATE INDEX idx_subscriptions_status ON subscriptions(status);

CREATE UNIQUE INDEX unique_active_subscription
ON subscriptions (account_id)
WHERE status IN ('active', 'trialing');

CREATE INDEX idx_payments_account ON payments(account_id);
CREATE INDEX idx_payments_status ON payments(status);

CREATE INDEX idx_credit_tx_wallet ON credit_wallet_transactions(wallet_id);
CREATE INDEX idx_credit_tx_wallet_created ON credit_wallet_transactions(wallet_id, created_at DESC);


CREATE UNIQUE INDEX idx_operations_lookup_key
ON operations (lookup_key);

CREATE INDEX idx_operation_tasks_account_id ON operation_tasks(account_id);
CREATE INDEX idx_operation_tasks_status ON operation_tasks(status);
CREATE INDEX idx_operation_tasks_operation_id ON operation_tasks(operation_id);

CREATE INDEX idx_operation_task_runs_task_id ON operation_task_runs(task_id);
CREATE INDEX idx_operation_task_runs_status ON operation_task_runs(status);

ALTER TABLE operation_task_results
ADD CONSTRAINT task_operation_results_task_run_unique
UNIQUE (task_run_id);

CREATE INDEX idx_operation_task_results_task_id ON operation_task_results(task_id);

----##############################
--- Triggers
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;


CREATE TRIGGER trg_users_updated
BEFORE UPDATE ON users
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_accounts_updated
BEFORE UPDATE ON accounts
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_roles_updated
BEFORE UPDATE ON roles
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_plans_updated
BEFORE UPDATE ON plans
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_subscriptions_updated
BEFORE UPDATE ON subscriptions
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_payments_updated
BEFORE UPDATE ON payments
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_credit_wallets_updated
BEFORE UPDATE ON credit_wallets
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_credit_wallet_transactions_updated
BEFORE UPDATE ON credit_wallet_transactions
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_operations_updated
BEFORE UPDATE ON operations
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_operation_tasks_updated
BEFORE UPDATE ON operation_tasks
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_operation_task_runs_updated
BEFORE UPDATE ON operation_task_runs
FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER trg_operation_task_results_updated
BEFORE UPDATE ON operation_task_results
FOR EACH ROW EXECUTE FUNCTION set_updated_at();


--- ################


--- ##############################
INSERT INTO roles (name) 
VALUES
('user'),
('admin'),
('office_billing'),
('superadmin') 
ON CONFLICT (name) DO NOTHING;

INSERT INTO plans (name, monthly_price_cents, monthly_credits, is_active, lookup_key)
VALUES
('Free',        0,     20,    TRUE, 'free'),
('Starter',     500,   100,   TRUE, 'starter'),
('Pro',         1500,  400,   TRUE, 'pro');

--- ###################
--- Operations
INSERT INTO operations (
    name,
    description,
    lookup_key,
    cost
) VALUES
(
    'Web Scraping',
    'Extract structured data from a web page using a headless browser',
    'web_scrape',
    5
),
(
    'Screenshot Page',
    'Capture a full-page screenshot of a given URL',
    'screenshot_page',
    2
),
(
    'HTML to Markdown',
    'Convert raw HTML content into clean Markdown',
    'html_to_markdown',
    1
);
