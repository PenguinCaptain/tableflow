-- for geography(Point) support
CREATE EXTENSION IF NOT EXISTS postgis;

-- for fast ILIKE '%…%' searches (optional)
CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE EXTENSION IF NOT EXISTS citext;