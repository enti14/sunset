// Sunset Cloud: the community backend for Sunset players. It stores the cosmetic each player
// wears and relays chat messages between them. Data lives in the D1 database `env.DB`.
// Clients use the JSON API under /api/v1. The page in public/ is a small test bench.

const COSMETICS = new Set([
  'ember', 'dusk', 'golden', 'midnight', 'aurora', 'ocean',
  'phoenix', 'starlight', 'sunflare', 'twilight', 'frost', 'sakura',
]);
const NAME = /^[\p{L}\p{N}_\- ]{1,24}$/u;
const MAX_BODY = 256;
const CHAT_GAP_MS = 1000;
const MAX_REASON = 200;
// A message with this many reports from different players is hidden from chat.
const HIDE_AT_REPORTS = 3;

let schemaReady;

function schema(db) {
  schemaReady ??= db.batch([
    db.prepare(
      `CREATE TABLE IF NOT EXISTS players (
        id TEXT PRIMARY KEY,
        token_hash TEXT NOT NULL,
        name TEXT NOT NULL,
        cosmetic TEXT,
        updated_at INTEGER NOT NULL
      )`,
    ),
    db.prepare(
      `CREATE TABLE IF NOT EXISTS messages (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        player_id TEXT NOT NULL,
        name TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        hidden INTEGER NOT NULL DEFAULT 0
      )`,
    ),
    db.prepare('CREATE INDEX IF NOT EXISTS messages_created ON messages (created_at)'),
    db.prepare(
      `CREATE TABLE IF NOT EXISTS reports (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        message_id INTEGER NOT NULL,
        reporter_id TEXT NOT NULL,
        reason TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        UNIQUE (message_id, reporter_id)
      )`,
    ),
  ]).then(() =>
    // Older databases made before reports had no `hidden` column.
    db.prepare('ALTER TABLE messages ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0').run().catch(() => {}),
  ).catch((error) => {
    schemaReady = undefined;
    throw error;
  });
  return schemaReady;
}

function json(data, status = 200) {
  return Response.json(data, {
    status,
    headers: { 'cache-control': 'no-store' },
  });
}

function fail(status, code, message) {
  return json({ error: code, message }, status);
}

async function hashToken(token) {
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(token));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

function bearer(request) {
  const header = request.headers.get('authorization') ?? '';
  const match = /^Bearer\s+(\S+)$/i.exec(header);
  return match ? match[1] : null;
}

async function playerOf(request, db) {
  const token = bearer(request);
  if (!token) return null;
  return db.prepare('SELECT id, name, cosmetic FROM players WHERE token_hash = ?')
    .bind(await hashToken(token)).first();
}

// GET /api/v1/me: the signed player's id and name, so a token alone links an account.
async function me(request, db) {
  const player = await playerOf(request, db);
  if (!player) return fail(401, 'unauthorized', 'Send your player token as "Authorization: Bearer <token>".');
  return json({ ok: true, player_id: player.id, name: player.name });
}

// GET /api/v1/cosmetics: every player's cosmetic (newest first, at most 200).
async function listCosmetics(db) {
  const { results } = await db.prepare(
    'SELECT id, name, cosmetic, updated_at FROM players ORDER BY updated_at DESC LIMIT 200',
  ).all();
  return json({
    players: results.map((row) => ({
      id: row.id,
      name: row.name,
      cosmetic: row.cosmetic ?? null,
      updated_at: row.updated_at,
    })),
  });
}

// PUT /api/v1/cosmetics: the signed player picks a cosmetic, or null for none.
async function setCosmetic(request, db, player) {
  let body;
  try {
    body = await request.json();
  } catch {
    return fail(400, 'bad_json', 'Send a JSON body: {"cosmetic": "aurora"} or {"cosmetic": null}.');
  }
  const cosmetic = body?.cosmetic ?? null;
  if (cosmetic !== null && !COSMETICS.has(cosmetic)) {
    return fail(400, 'unknown_cosmetic', 'That cosmetic does not exist.');
  }
  await db.prepare('UPDATE players SET cosmetic = ?, updated_at = ? WHERE id = ?')
    .bind(cosmetic, Date.now(), player.id).run();
  return json({ ok: true, player_id: player.id, cosmetic });
}

// POST /api/v1/register: a new player id and a private token. The token is shown once.
async function register(request, db) {
  let body;
  try {
    body = await request.json();
  } catch {
    return fail(400, 'bad_json', 'Send a JSON body: {"name": "YourName"}.');
  }
  const name = typeof body?.name === 'string' ? body.name.trim() : '';
  if (!NAME.test(name)) {
    return fail(400, 'bad_name', 'Use 1 to 24 letters, numbers, spaces, "-" or "_".');
  }
  const token = `sst_${[...crypto.getRandomValues(new Uint8Array(24))]
    .map((b) => b.toString(16).padStart(2, '0')).join('')}`;
  const id = crypto.randomUUID();
  await db.prepare(
    'INSERT INTO players (id, token_hash, name, cosmetic, updated_at) VALUES (?, ?, ?, NULL, ?)',
  ).bind(id, await hashToken(token), name, Date.now()).run();
  return json({ ok: true, player_id: id, token }, 201);
}

// GET /api/v1/chat?since=<id>&limit=<n>: messages after `since`, oldest first.
async function readChat(url, db) {
  const since = Number.parseInt(url.searchParams.get('since') ?? '0', 10);
  const limit = Math.min(Math.max(Number.parseInt(url.searchParams.get('limit') ?? '50', 10) || 50, 1), 100);
  const { results } = await db.prepare(
    'SELECT id, name, body, created_at FROM messages WHERE id > ? AND hidden = 0 ORDER BY id ASC LIMIT ?',
  ).bind(Number.isFinite(since) && since > 0 ? since : 0, limit).all();
  return json({
    messages: results.map((row) => ({
      id: row.id,
      name: row.name,
      body: row.body,
      at: row.created_at,
    })),
  });
}

// POST /api/v1/chat: the signed player sends one message.
async function sendChat(request, db, player) {
  let body;
  try {
    body = await request.json();
  } catch {
    return fail(400, 'bad_json', 'Send a JSON body: {"body": "Hello"}.');
  }
  const text = typeof body?.body === 'string' ? body.body.trim() : '';
  if (!text || text.length > MAX_BODY || /[\u0000-\u001f\u007f]/.test(text)) {
    return fail(400, 'bad_body', `Messages need 1 to ${MAX_BODY} printable characters.`);
  }
  const now = Date.now();
  const last = await db.prepare('SELECT created_at FROM messages WHERE player_id = ? ORDER BY id DESC LIMIT 1')
    .bind(player.id).first();
  if (last && now - last.created_at < CHAT_GAP_MS) {
    return fail(429, 'too_fast', 'Wait a moment before the next message.');
  }
  const { meta } = await db.prepare(
    'INSERT INTO messages (player_id, name, body, created_at) VALUES (?, ?, ?, ?)',
  ).bind(player.id, player.name, text, now).run();
  return json({ ok: true, id: meta.last_row_id, name: player.name, body: text, at: now }, 201);
}

// POST /api/v1/report: a signed player reports a chat message. Three reports from different
// players hide the message.
async function report(request, db, player) {
  let body;
  try {
    body = await request.json();
  } catch {
    return fail(400, 'bad_json', 'Send a JSON body: {"message_id": 12, "reason": "Spam"}.');
  }
  const messageId = Number(body?.message_id);
  if (!Number.isInteger(messageId) || messageId <= 0) {
    return fail(400, 'bad_message', 'Send the numeric id of the message to report.');
  }
  const reason = typeof body?.reason === 'string' ? body.reason.trim().slice(0, MAX_REASON) : '';
  const message = await db.prepare('SELECT id, player_id FROM messages WHERE id = ?').bind(messageId).first();
  if (!message) return fail(404, 'not_found', 'No such message.');
  if (message.player_id === player.id) {
    return fail(400, 'own_message', 'You cannot report your own message.');
  }
  await db.prepare(
    'INSERT OR IGNORE INTO reports (message_id, reporter_id, reason, created_at) VALUES (?, ?, ?, ?)',
  ).bind(messageId, player.id, reason, Date.now()).run();
  const row = await db.prepare('SELECT COUNT(*) AS n FROM reports WHERE message_id = ?')
    .bind(messageId).first();
  const reports = Number(row?.n ?? 0);
  if (reports >= HIDE_AT_REPORTS) {
    await db.prepare('UPDATE messages SET hidden = 1 WHERE id = ?').bind(messageId).run();
  }
  return json({ ok: true, message_id: messageId, reports, hidden: reports >= HIDE_AT_REPORTS });
}

async function api(request, url, env) {
  await schema(env.DB);
  const path = url.pathname;
  const method = request.method;

  if (path === '/api/health' && method === 'GET') {
    return json({ ok: true, service: 'sunset-cloud' });
  }
  if (path === '/api/v1/register' && method === 'POST') return register(request, env.DB);
  if (path === '/api/v1/me' && method === 'GET') return me(request, env.DB);
  if (path === '/api/v1/cosmetics' && method === 'GET') return listCosmetics(env.DB);
  if (path === '/api/v1/chat' && method === 'GET') return readChat(url, env.DB);

  if (path === '/api/v1/cosmetics' && method === 'PUT') {
    const player = await playerOf(request, env.DB);
    if (!player) return fail(401, 'unauthorized', 'Send your player token as "Authorization: Bearer <token>".');
    return setCosmetic(request, env.DB, player);
  }
  if (path === '/api/v1/chat' && method === 'POST') {
    const player = await playerOf(request, env.DB);
    if (!player) return fail(401, 'unauthorized', 'Send your player token as "Authorization: Bearer <token>".');
    return sendChat(request, env.DB, player);
  }
  if (path === '/api/v1/report' && method === 'POST') {
    const player = await playerOf(request, env.DB);
    if (!player) return fail(401, 'unauthorized', 'Send your player token as "Authorization: Bearer <token>".');
    return report(request, env.DB, player);
  }
  return fail(404, 'not_found', 'No such API route.');
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname.startsWith('/api/')) {
      try {
        return await api(request, url, env);
      } catch (error) {
        console.error('sunset-cloud:', error);
        return fail(500, 'server_error', 'The server could not answer. Try again.');
      }
    }
    const response = await env.ASSETS.fetch(request);
    if (response.status === 404 && request.method === 'GET' && !url.pathname.includes('.')) {
      return env.ASSETS.fetch(new Request(new URL('/', url), request));
    }
    return response;
  },
};
