// Test bench for Sunset Cloud: register, pick a cosmetic and chat.
const COSMETICS = [
  'ember', 'dusk', 'golden', 'midnight', 'aurora', 'ocean',
  'phoenix', 'starlight', 'sunflare', 'twilight', 'frost', 'sakura',
];
const store = {
  get token() { return localStorage.getItem('sunset-cloud-token') ?? ''; },
  set token(value) { localStorage.setItem('sunset-cloud-token', value); },
  get name() { return localStorage.getItem('sunset-cloud-name') ?? ''; },
  set name(value) { localStorage.setItem('sunset-cloud-name', value); },
};
const $ = (id) => document.getElementById(id);
let lastId = 0;

async function api(path, options = {}) {
  const headers = { 'content-type': 'application/json', ...(options.headers ?? {}) };
  if (store.token) headers.authorization = `Bearer ${store.token}`;
  const response = await fetch(path, { ...options, headers });
  const data = await response.json().catch(() => ({}));
  if (!response.ok) throw new Error(data.message ?? `Request failed (${response.status})`);
  return data;
}

function showWho() {
  $('who').textContent = store.token
    ? `Signed in as ${store.name}. Token saved in this browser.`
    : 'No token yet.';
  for (const id of ['chat-body', 'cosmetic-select']) {
    const button = $(id).form.querySelector('button');
    if (button) button.disabled = !store.token;
  }
}

async function refreshPlayers() {
  const { players } = await api('/api/v1/cosmetics');
  const list = $('player-list');
  list.replaceChildren();
  for (const p of players) {
    const li = document.createElement('li');
    li.textContent = `${p.name} — ${p.cosmetic ?? 'no cosmetic'}`;
    list.append(li);
  }
  $('cosmetic-note').textContent = `${players.length} player(s) stored.`;
}

async function pollChat() {
  try {
    const { messages } = await api(`/api/v1/chat?since=${lastId}`);
    const list = $('messages');
    for (const m of messages) {
      lastId = Math.max(lastId, m.id);
      const li = document.createElement('li');
      const who = document.createElement('b');
      who.textContent = `${m.name}: `;
      const report = document.createElement('button');
      report.type = 'button';
      report.className = 'report';
      report.textContent = 'Report';
      report.addEventListener('click', async () => {
        try {
          await api('/api/v1/report', {
            method: 'POST',
            body: JSON.stringify({ message_id: m.id, reason: 'Reported from the web page' }),
          });
          $('chat-note').textContent = `Message ${m.id} reported.`;
        } catch (error) {
          $('chat-note').textContent = error.message;
        }
      });
      li.append(who, document.createTextNode(m.body), report);
      list.append(li);
    }
    if (messages.length) list.scrollTop = list.scrollHeight;
  } catch (error) {
    $('chat-note').textContent = error.message;
  }
}

const select = $('cosmetic-select');
for (const value of ['', ...COSMETICS]) {
  const option = document.createElement('option');
  option.value = value;
  option.textContent = value || 'no cosmetic';
  select.append(option);
}

$('register-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  try {
    const data = await api('/api/v1/register', {
      method: 'POST',
      body: JSON.stringify({ name: $('name').value }),
    });
    store.token = data.token;
    store.name = $('name').value.trim();
    showWho();
    $('chat-note').textContent = `Token: ${data.token} (shown once — copy it now)`;
  } catch (error) {
    $('who').textContent = error.message;
  }
});

$('cosmetic-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  try {
    const cosmetic = select.value || null;
    await api('/api/v1/cosmetics', { method: 'PUT', body: JSON.stringify({ cosmetic }) });
    await refreshPlayers();
  } catch (error) {
    $('cosmetic-note').textContent = error.message;
  }
});

$('chat-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const input = $('chat-body');
  try {
    await api('/api/v1/chat', { method: 'POST', body: JSON.stringify({ body: input.value }) });
    input.value = '';
    $('chat-note').textContent = '';
    await pollChat();
  } catch (error) {
    $('chat-note').textContent = error.message;
  }
});

showWho();
refreshPlayers().catch((error) => { $('cosmetic-note').textContent = error.message; });
pollChat();
setInterval(pollChat, 2000);
