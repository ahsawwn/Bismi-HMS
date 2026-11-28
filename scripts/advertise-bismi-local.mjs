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

function readName(buffer, offset, seen = new Set(), depth = 0) {
  if (offset >= buffer.length || depth > 16 || seen.has(offset)) {
    throw new Error("Invalid DNS name");
  }
  seen.add(offset);
  const labels = [];
  let cursor = offset;
  while (cursor < buffer.length) {
    const length = buffer[cursor];
    if (length === 0) return { name: labels.join(".").toLowerCase(), end: cursor + 1 };
    if ((length & 0xc0) === 0xc0) {
      if (cursor + 1 >= buffer.length) throw new Error("Truncated DNS pointer");
      const pointer = ((length & 0x3f) << 8) | buffer[cursor + 1];
      const referenced = readName(buffer, pointer, seen, depth + 1);
      return {
        name: [...labels, referenced.name].filter(Boolean).join(".").toLowerCase(),
        end: cursor + 2,
      };
    }
    if ((length & 0xc0) !== 0 || cursor + 1 + length > buffer.length) {
      throw new Error("Invalid DNS label");
    }
    labels.push(buffer.toString("ascii", cursor + 1, cursor + 1 + length));
    cursor += 1 + length;
  }
  throw new Error("Truncated DNS name");
}

function parseQuestions(query, count) {
  const questions = [];
  let offset = 12;
  for (let index = 0; index < count; index++) {
    const name = readName(query, offset);
    if (name.end + 4 > query.length) throw new Error("Truncated DNS question");
    questions.push({
      name: name.name,
      type: query.readUInt16BE(name.end),
      class: query.readUInt16BE(name.end + 2),
    });
    offset = name.end + 4;
  }
  return { questions, end: offset };
}

/** Builds one mDNS A answer when any question asks for the local name. */
export function responseFor(query, ip) {
  try {
    if (query.length < 12) return null;
    const count = query.readUInt16BE(4);
    if (count < 1) return null;
    const parsed = parseQuestions(query, count);
    const matches = parsed.questions.some(
      (question) =>
        question.name === DOMAIN &&
        (question.type === 1 || question.type === 255) &&
        (question.class === 1 || question.class === 255),
    );
    if (!matches) return null;

    const octets = ip.split(".").map(Number);
    if (octets.length !== 4 || octets.some((part) => !Number.isInteger(part) || part < 0 || part > 255)) {
      return null;
    }

    const header = Buffer.alloc(12);
    query.copy(header, 0, 0, 2);
    header.writeUInt16BE(0x8400, 2); // response, authoritative answer
    header.writeUInt16BE(parsed.questions.length, 4); // echo every question
    header.writeUInt16BE(1, 6); // one A answer

    const answerName = Buffer.from([0xc0, 0x0c]); // pointer to first question name
    const answer = Buffer.alloc(10);
    answer.writeUInt16BE(1, 0); // A
    answer.writeUInt16BE(1, 2); // IN
    answer.writeUInt32BE(120, 4); // two-minute TTL
    answer.writeUInt16BE(4, 8);

    return Buffer.concat([
      header,
      query.subarray(12, parsed.end),
      answerName,
      answer,
      Buffer.from(octets),
    ]);
  } catch {
    return null;
  }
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
