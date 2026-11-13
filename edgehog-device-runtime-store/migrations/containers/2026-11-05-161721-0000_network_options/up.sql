CREATE TABLE IF NOT EXISTS network_options (
    id BLOB PRIMARY KEY NOT NULL,
    container_id BLOB NOT NULL,
    network_id BLOB NOT NULL,
    status INTEGER NOT NULL,
    ipv4_address TEXT,
    ipv6_address TEXT,
    link_local_ips TEXT,
    links TEXT,
    mac_address TEXT,
    aliases TEXT,
    driver_opt_keys TEXT,
    driver_opt_values TEXT,
    gw_priority BIGINT,
    gateway TEXT,
    ip_address TEXT,
    ip_prefix_len INTEGER,
    ipv6_gateway TEXT,
    global_ipv6_address TEXT,
    global_ipv6_prefix_len BIGINT,
    dns_names TEXT,

    UNIQUE (network_id, container_id),

    FOREIGN KEY (network_id) REFERENCES networks(id),
    FOREIGN KEY (container_id) REFERENCES containers(id)
);


-- CREATE TABLE IF NOT EXISTS network_options_missing_network (
--     network_options_id BLOB NOT NULL,
--     network_id BLOB NOT NULL,
--     PRIMARY KEY (network_id, network_options_id),
--     FOREIGN KEY (container_id) REFERENCES containers(id),
--     UNIQUE (network_options_id)


-- CREATE TABLE IF NOT EXISTS container_network_options (
--     container_id BLOB NOT NULL,
--     network_options_id BLOB NOT NULL,
--     PRIMARY KEY (container_id, network_options_id),
--     FOREIGN KEY (container_id) REFERENCES containers(id),
--     FOREIGN KEY (network_options_id) REFERENCES network_options(id)
-- );

-- CREATE TABLE IF NOT EXISTS container_missing_network_options (
--     container_id BLOB NOT NULL,
--     network_options_id BLOB NOT NULL,
--     PRIMARY KEY (container_id, network_options_id),
--     FOREIGN KEY (container_id) REFERENCES containers(id),
-- );
