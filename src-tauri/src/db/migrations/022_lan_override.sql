-- Manual LAN address for the access guard. Blank = auto-detect the server's
-- own address; set it when auto-detect picks the wrong adapter (VPN, Wi-Fi +
-- Ethernet). Only private IPv4 addresses are accepted.
INSERT INTO settings (key, value)
VALUES ('lan_override_ip', '')
ON CONFLICT(key) DO NOTHING;
