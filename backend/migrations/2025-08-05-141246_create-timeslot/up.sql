-- Your SQL goes here
-- one row per restaurant + calendar date
CREATE TABLE availabilities (
  id             SERIAL      PRIMARY KEY,
  restaurant_id  UUID        NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
  date           DATE        NOT NULL,
  created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (restaurant_id, date)
);

-- time‐slots within each day
CREATE TABLE time_slots (
  id                     SERIAL      PRIMARY KEY,
  availability_id        INT         NOT NULL REFERENCES availabilities(id) ON DELETE CASCADE,
  start_time             TIMESTAMPTZ NOT NULL,
  end_time               TIMESTAMPTZ NOT NULL,
  available_table_count  INT         NOT NULL CHECK (available_table_count >= 0),
  created_at             TIMESTAMPTZ NOT NULL DEFAULT now(),
  CHECK (end_time > start_time)
);

CREATE INDEX ON availabilities (restaurant_id, date);
CREATE INDEX ON time_slots     (availability_id, start_time);