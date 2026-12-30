// Sunset's website: static assets served from the Sites asset store.
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    // A clean single-page site: unknown paths fall back to index.html.
    let response = await env.ASSETS.fetch(request);
    if (response.status === 404 && request.method === 'GET' && !url.pathname.includes('.')) {
      return env.ASSETS.fetch(new Request(new URL('/', url), request));
    }
    return response;
  },
};
