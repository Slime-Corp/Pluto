#!/usr/bin/env node
// Stands for a push service (RFC 8030) and for its application on the phone, on this machine alone:
// a debug build of the Android app in the emulator receives by it (FakePushApp.kt), and no message
// leaves the computer.
//
// usage: scripts/fake-push-service.mjs [port, 3998]
//
// The server posts to /push/<token>. The phone is woken through `adb` (`ADB` names another command)
// for each message, unless it is away. What to do is told by a request to /control/<word>:
//   down, up      the service refuses with 503, or takes again
//   away, back    the phone hears nothing, then everything that is still held for it
//   gone          the service forgets the phone: 404
//   log           what was posted: JSON, a line each, with the time in milliseconds
import { execFile } from "node:child_process";
import { createServer } from "node:http";

const port = Number(process.argv[2] ?? 3998);
const adb = process.env.ADB ?? "adb";
const log = [];
/** The messages that the phone has not taken, by token; one that is newer replaces its topic's. */
const held = new Map();
let isDown = false;
let isAway = false;
let last = 0;

const note = (what, more) => void log.push(JSON.stringify({ at: Date.now(), what, ...more }));

function wake(token) {
  if (isAway || held.get(token)?.length === 0) return;
  const receiver = "app.pluto.mobile/.FakePushApp";
  const args = ["shell", "am", "broadcast", "-n", receiver, "-a", "fake.PULL", "--es", "token", token];
  execFile(adb, args, (error) => {
    if (error) console.error(`the phone was not woken: ${error.message}`);
  });
}

const controls = {
  down: () => void (isDown = true),
  up: () => void (isDown = false),
  away: () => void (isAway = true),
  back: () => {
    isAway = false;
    for (const token of held.keys()) wake(token);
  },
  gone: () => held.clear(),
  log: () => log.join("\n"),
};

const phone = {
  register: (token) => {
    if (!held.has(token)) held.set(token, []);
    return `http://127.0.0.1:${port}/push/${token}`;
  },
  unregister: (token) => void held.delete(token),
  acknowledged: (_token, id) => note("acknowledged", { id }),
  pull: (token) => {
    const messages = held.get(token) ?? [];
    held.set(token, []);
    for (const { id } of messages) note("pulled", { id });
    return messages.map(({ body, id }) => `${id} ${body.toString("base64")}`).join("\n");
  },
};

function pushed(token, headers, body) {
  const said = { topic: headers.topic, ttl: headers.ttl, urgency: headers.urgency, bytes: body.length };
  const status = isDown ? 503 : held.has(token) ? 201 : 404;
  note("posted", { status, ...said });
  if (status !== 201) return status;
  const id = String(++last);
  const others = held.get(token).filter(({ topic }) => topic === undefined || topic !== headers.topic);
  held.set(token, [...others, { id, body, topic: headers.topic }]);
  wake(token);
  return status;
}

createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const [, place, ...rest] = new URL(request.url, "http://here").pathname.split("/");
  if (place === "push" && request.method === "POST") {
    response.writeHead(pushed(rest[0], request.headers, Buffer.concat(chunks))).end();
    return;
  }
  const act = place === "control" ? controls[rest[0]] : place === "phone" ? phone[rest[0]] : undefined;
  if (act === undefined) response.writeHead(404).end();
  else response.end(act(...rest.slice(1)) ?? "");
}).listen(port, "127.0.0.1", () => console.log(`push service: http://127.0.0.1:${port}`));
