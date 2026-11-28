// Minimal mDNS responder: advertises bismi.local on the LAN only.
// Run on the host PC beside the embedded server: node scripts/advertise-bismi-local.mjs
// Phones and desktops with mDNS then resolve https://bismi.local:3777.
import dgram from "node:dgram";
import os from "node:os";
import path from "node:path";
import { pathToFileURL } from "node:url";

const DOMAIN = (process.env.BCH_MDNS_NAME ?? "bismi.local").toLowerCase().replace(/\.$/, "");
const MULTICAST = "224.0.0.251";
const PORT = 5353;

function lanIp() {
  const override = process.env.BCH_LAN_IP;
  if (override) return override;
  const addresses = Object.values(os.networkInterfaces())
    .flatMap((entries) => entries ?? [])
    .filter((entry) => entry.family === "IPv4" && !entry.internal)
    .map((entry) => entry.address)
    .filter((address) => !address.startsWith("169.254."));
  // Prefer common home/office LAN ranges over virtual adapters such as WSL or
  // Hyper-V switches, which often appear first on Windows hosts.
  const address =
    addresses.find((value) => value.startsWith("192.168.")) ??
    addresses.find((value) => value.startsWith("10.")) ??
    addresses.find((value) => /^172\.(1[6-9]|2\d|3[01])\./.test(value)) ??
    addresses[0];
  if (!address) throw new Error("No LAN IPv4 address found. Set BCH_LAN_IP=<host-ip>.");
  return address;
}

function readName(buffer, offset) {
  const labels = [];
  let cursor = offset;
  while (cursor < buffer.length) {
    const length = buffer[cursor];
    if (length === 0) return { name: labels.join(".").toLowerCase(), end: cursor + 1 };
    if ((length & 0xc0) === 0xc0) {
      const pointer = ((length & 0x3f) << 8) | buffer[cursor + 1];
      const referenced = readName(buffer, pointer);
      return {
        name: [...labels, referenced.name].filter(Boolean).join(".").toLowerCase(),
        end: cursor + 2,
      };
    }
    labels.push(buffer.toString("ascii", cursor + 1, cursor + 1 + length));
    cursor += 1 + length;
  }
  return { name: labels.join(".").toLowerCase(), end: cursor };
}

/** Builds an mDNS A answer for one matching question, reusing the question bytes. */
export function responseFor(query, ip) {
  if (query.length < 12 || query.readUInt16BE(4) < 1) return null;
  const question = readName(query, 12);
  if (question.end + 4 > query.length) return null;
  const type = query.readUInt16BE(question.end);
  if (question.name !== DOMAIN || (type !== 1 && type !== 255)) return null;

  const octets = ip.split(".").map(Number);
  if (octets.length !== 4 || octets.some((part) => !Number.isInteger(part) || part < 0 || part > 255)) {
    return null;
  }

  const header = Buffer.alloc(12);
  query.copy(header, 0, 0, 2);
  header.writeUInt16BE(0x8400, 2); // response, authoritative answer
  header.writeUInt16BE(1, 4); // one question echoed
  header.writeUInt16BE(1, 6); // one answer

  const answerName = Buffer.from([0xc0, 0x0c]); // pointer to first question name
  const answer = Buffer.alloc(10);
  answer.writeUInt16BE(1, 0); // A
  answer.writeUInt16BE(1, 2); // IN
  answer.writeUInt32BE(120, 4); // two-minute TTL
  answer.writeUInt16BE(4, 8);

  return Buffer.concat([
    header,
    query.subarray(12, question.end + 4),
    answerName,
    answer,
    Buffer.from(octets),
  ]);
}

export function start() {
  const ip = lanIp();
  const socket = dgram.createSocket({ type: "udp4", reuseAddr: true });

  socket.on("message", (message, sender) => {
    const response = responseFor(message, ip);
    if (!response) return;
    socket.send(response, PORT, MULTICAST);
    // Answer unicast too: some resolvers query from an ephemeral port.
    if (sender.port !== PORT) socket.send(response, sender.port, sender.address);
  });

  socket.on("error", (error) => {
    console.error(`mDNS responder failed: ${error.message}`);
    process.exitCode = 1;
  });

  socket.bind(PORT, () => {
    try {
      socket.setMulticastInterface(ip);
      socket.addMembership(MULTICAST);
      socket.setMulticastLoopback(false);
    } catch (error) {
      console.error(`Could not join ${MULTICAST}: ${error.message}`);
      process.exit(1);
    }
    console.log(`Advertising ${DOMAIN} -> ${ip} on ${MULTICAST}:${PORT} (LAN only)`);
  });

  return socket;
}

const invokedDirectly =
  process.argv[1] && pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url;
if (invokedDirectly) start();
