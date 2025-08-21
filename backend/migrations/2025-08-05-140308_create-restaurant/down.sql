-- This file should undo anything in `up.sql`
DROP TABLE IF EXISTS restaurant_thumbnails CASCADE;
DROP TABLE IF EXISTS restaurant_services CASCADE;
DROP TABLE IF EXISTS restaurant_payment_methods CASCADE;
DROP TABLE IF EXISTS restaurant_special_preferences CASCADE;
DROP TABLE IF EXISTS restaurant_cuisines CASCADE;
DROP TABLE IF EXISTS cuisines CASCADE;
DROP TABLE IF EXISTS restaurant_price_ranges CASCADE;
DROP TABLE IF EXISTS restaurants CASCADE;

DROP TYPE IF EXISTS meal_type;
DROP TYPE IF EXISTS smoking_preference;
DROP TYPE IF EXISTS special_preference;
DROP TYPE IF EXISTS payment_method;
DROP TYPE IF EXISTS service_option;
DROP TYPE IF EXISTS price_level;
DROP TYPE IF EXISTS reservation_status;