CREATE TABLE menus (
    id UUID PRIMARY KEY,
    name VARCHAR NOT NULL,
    description TEXT,
    price BIGINT NOT NULL
);
