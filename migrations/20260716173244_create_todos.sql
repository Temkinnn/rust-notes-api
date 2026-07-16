
CREATE TABLE IF NOT EXISTS users (
  id Serial Primary key,
  username Text NOT NULL UNIQUE,
  created_at Timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS todos (
  id Serial Primary key,
  title Text NOT NULL UNIQUE,
  description Text,
  created_at Timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  user_id Integer NOT NULL references users(id) On Delete Cascade
);

