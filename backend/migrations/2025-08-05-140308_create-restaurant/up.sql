-- Your SQL goes here

CREATE TYPE meal_type AS ENUM ('LUNCH', 'DINNER');

CREATE TYPE smoking_preference AS ENUM ('SMOKING', 'NON_SMOKING', 'ANY');

CREATE TYPE special_preference AS ENUM ('ALL_YOU_CAN_EAT', 'ALL_YOU_CAN_DRINK');

CREATE TYPE payment_method AS ENUM ('CASH', 'CREDIT_CARD', 'QR');

CREATE TYPE service_option AS ENUM ('DINE_IN', 'TAKEOUT', 'DELIVERY');

CREATE TYPE price_level AS ENUM (
    'UNSPECIFIED',
    'FREE',
    'INEXPENSIVE',
    'MODERATE',
    'EXPENSIVE',
    'VERY_EXPENSIVE'
);

CREATE TYPE reservation_status AS ENUM ('PENDING', 'CONFIRMED', 'CANCELLED');

CREATE TABLE restaurants (
  id            UUID                PRIMARY KEY DEFAULT gen_random_uuid(),
  name          TEXT                NOT NULL,
  description   TEXT,
  address       TEXT,
  area          TEXT,
  location      GEOGRAPHY(Point,4326) NOT NULL,  -- for ST_DWithin()
  price_level   price_level         NOT NULL DEFAULT 'UNSPECIFIED',
  rating        NUMERIC(2,1)        NOT NULL CHECK (rating BETWEEN 0 AND 5),
  comment_count INT                 NOT NULL DEFAULT 0,
  smoking       smoking_preference NOT NULL DEFAULT 'ANY',
  timezone      TEXT                NOT NULL DEFAULT '+0800',
  created_at    TIMESTAMPTZ         NOT NULL DEFAULT now(),
  updated_at    TIMESTAMPTZ         NOT NULL DEFAULT now()
);

CREATE TABLE restaurant_price_ranges (
  restaurant_id UUID       NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
  meal_type     meal_type  NOT NULL,
  price_from    INT        NOT NULL CHECK (price_from >= 0),
  price_to      INT        NOT NULL CHECK (price_to >= price_from),
  PRIMARY KEY (restaurant_id, meal_type)
);

CREATE TABLE cuisines (
  id   SERIAL PRIMARY KEY,
  name TEXT   NOT NULL UNIQUE
);
CREATE TABLE restaurant_cuisines (
  restaurant_id UUID REFERENCES restaurants(id) ON DELETE CASCADE,
  cuisine_id    INT  REFERENCES cuisines(id) ON DELETE CASCADE,
  PRIMARY KEY (restaurant_id, cuisine_id)
);

CREATE TABLE restaurant_special_preferences (
  restaurant_id      UUID               REFERENCES restaurants(id) ON DELETE CASCADE,
  special_preference special_preference NOT NULL,
  PRIMARY KEY (restaurant_id, special_preference)
);

CREATE TABLE restaurant_payment_methods (
  restaurant_id  UUID           REFERENCES restaurants(id) ON DELETE CASCADE,
  payment_method payment_method NOT NULL,
  PRIMARY KEY (restaurant_id, payment_method)
);

CREATE TABLE restaurant_services (
  restaurant_id  UUID           REFERENCES restaurants(id) ON DELETE CASCADE,
  service_option service_option NOT NULL,
  PRIMARY KEY (restaurant_id, service_option)
);

-- thumbnails (you need a list of URLs)
CREATE TABLE restaurant_thumbnails (
  id            SERIAL      PRIMARY KEY,
  restaurant_id UUID        NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
  url           TEXT        NOT NULL,
  sort_order    INT         NOT NULL DEFAULT 0
);

-- geospatial "near me"
CREATE INDEX ON restaurants USING GIST(location);

-- fast keyword search on name (and optionally address)
CREATE INDEX ON restaurants USING GIN (name gin_trgm_ops);

-- filter/join performance
CREATE INDEX ON restaurant_price_ranges (restaurant_id);
CREATE INDEX ON restaurant_cuisines     (cuisine_id);
CREATE INDEX ON restaurant_special_preferences (special_preference);
CREATE INDEX ON restaurant_payment_methods  (payment_method);
CREATE INDEX ON restaurant_services         (service_option);
CREATE INDEX ON restaurant_thumbnails       (restaurant_id);