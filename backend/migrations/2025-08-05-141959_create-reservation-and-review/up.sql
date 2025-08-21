-- Your SQL goes here

CREATE TABLE reservations (
  id             SERIAL             PRIMARY KEY,
  user_id        UUID               NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  restaurant_id  UUID               NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
  time_slot_id   INT                NOT NULL REFERENCES time_slots(id) ON DELETE CASCADE,
  guest_count    INT                NOT NULL CHECK (guest_count > 0),
  status         reservation_status NOT NULL DEFAULT 'PENDING',
  created_at     TIMESTAMPTZ        NOT NULL DEFAULT now(),
  updated_at     TIMESTAMPTZ        NOT NULL DEFAULT now()
);


CREATE TABLE reviews (
  id             SERIAL      PRIMARY KEY,
  user_id        UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  restaurant_id  UUID        NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
  reservation_id INT         UNIQUE REFERENCES reservations(id) ON DELETE SET NULL,
  rating         INT         NOT NULL CHECK (rating BETWEEN 1 AND 10),
  content        TEXT,
  created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE review_versions (
  id             SERIAL      PRIMARY KEY,
  review_id      INT         NOT NULL REFERENCES reviews(id) ON DELETE CASCADE,
  version_number INT         NOT NULL DEFAULT 0,
  content        TEXT        NOT NULL,
  rating         INT         NOT NULL CHECK (rating BETWEEN 1 AND 10),
  created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX ON reservations    (user_id);
CREATE INDEX ON reservations    (restaurant_id);
CREATE INDEX ON reviews         (user_id);
CREATE INDEX ON reviews         (restaurant_id);
CREATE INDEX ON review_versions (review_id);