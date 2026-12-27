// Volt Browser — Built-in 7TV Emote Injector (Twitch & Kick)
// Fixed: safe document_start initialization, numeric Twitch ID lookup via api.ivr.fi,
// initial DOM sweep after load, and live MutationObserver for incoming chat lines.
(() => {
  const host = (location.hostname || '').toLowerCase();
  if (!host.includes('twitch.tv') && !host.includes('kick.com')) return;
  if (window.__volt7tvLoaded) return;
  window.__volt7tvLoaded = true;

  const emoteMap = new Map();
  let lastChannel = '';
  let globalCount = 0;
  let channelCount = 0;

  const CHAT_SELECTORS = host.includes('kick.com')
    ? '[data-chat-entry], .chat-entry-content, .break-words'
    : '[data-a-target="chat-line-message-body"], [data-a-target="chat-message-text"], .text-fragment';

  function injectStyles() {
    const parent = document.head || document.documentElement;
    if (!parent || document.getElementById('volt-7tv-style')) return;
    const style = document.createElement('style');
    style.id = 'volt-7tv-style';
    style.textContent = `
      .volt-7tv-emote {
        display: inline-block !important;
        height: 1.9em !important;
        width: auto !important;
        vertical-align: middle !important;
        margin: -3px 2px !important;
        object-fit: contain !important;
      }
      #volt-7tv-badge {
        position: fixed;
        bottom: 14px;
        right: 16px;
        z-index: 2147483647;
        background: rgba(15, 18, 26, 0.92);
        color: #67e8f9;
        border: 1px solid rgba(6, 182, 212, 0.45);
        border-radius: 999px;
        padding: 5px 12px;
        font: 600 11.5px/1.4 "Segoe UI", system-ui, sans-serif;
        box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
        pointer-events: none;
        opacity: 0;
        transition: opacity 220ms ease;
      }
    `;
    parent.appendChild(style);
  }

  function showStatus(text) {
    const target = document.body || document.documentElement;
    if (!target) return;
    let badge = document.getElementById('volt-7tv-badge');
    if (!badge) {
      badge = document.createElement('div');
      badge.id = 'volt-7tv-badge';
      target.appendChild(badge);
    }
    badge.textContent = text;
    badge.style.opacity = '1';
    clearTimeout(badge.__t);
    badge.__t = setTimeout(() => { badge.style.opacity = '0'; }, 3500);
  }

  function registerEmotes(list) {
    if (!Array.isArray(list)) return 0;
    let added = 0;
    for (const e of list) {
      const name = e?.name;
      const hostObj = e?.data?.host;
      if (!name || !hostObj?.url) continue;
      const files = Array.isArray(hostObj.files) ? hostObj.files : [];
      const pick =
        files.find(f => f.name === '2x.webp') ||
        files.find(f => f.name === '1x.webp') ||
        files.find(f => f.name && f.name.endsWith('.webp')) ||
        files.find(f => f.name && f.name.endsWith('.avif')) ||
        files[0];
      if (!pick) continue;
      const base = hostObj.url.startsWith('//') ? `https:${hostObj.url}` : hostObj.url;
      emoteMap.set(name, `${base}/${pick.name}`);
      added++;
    }
    return added;
  }

  function replaceTextNode(node) {
    const text = node.nodeValue;
    if (!text || !text.trim()) return;
    const parts = text.split(/(\s+)/);
    let hasEmote = false;
    for (const p of parts) {
      if (emoteMap.has(p)) { hasEmote = true; break; }
    }
    if (!hasEmote) return;

    const frag = document.createDocumentFragment();
    for (const p of parts) {
      const url = emoteMap.get(p);
      if (url) {
        const img = document.createElement('img');
        img.src = url;
        img.alt = p;
        img.title = `7TV: ${p}`;
        img.loading = 'lazy';
        img.decoding = 'async';
        img.className = 'volt-7tv-emote';
        frag.appendChild(img);
      } else {
        frag.appendChild(document.createTextNode(p));
      }
    }
    if (node.parentNode) node.parentNode.replaceChild(frag, node);
  }

  function processElement(el) {
    if (!el || el.nodeType !== 1) return;
    if (el.dataset && el.dataset.volt7tv === '1') return;
    if (el.dataset) el.dataset.volt7tv = '1';

    const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT, {
      acceptNode(n) {
        const tag = n.parentElement && n.parentElement.tagName;
        if (tag === 'IMG' || tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SCRIPT' || tag === 'STYLE' || tag === 'BUTTON') {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      }
    });
    let cur = walker.nextNode();
    while (cur) {
      const next = walker.nextNode();
      replaceTextNode(cur);
      cur = next;
    }
  }

  function sweepExistingChat() {
    if (emoteMap.size === 0) return;
    document.querySelectorAll(CHAT_SELECTORS).forEach(processElement);
  }

  async function loadGlobalEmotes() {
    try {
      const res = await fetch('https://7tv.io/v3/emote-sets/global');
      if (!res.ok) return;
      const data = await res.json();
      globalCount = registerEmotes(data.emotes);
      if (globalCount > 0) {
        sweepExistingChat();
        showStatus(`7TV active · ${globalCount} global emotes`);
      }
    } catch (e) {}
  }

  async function loadTwitchChannelEmotes(login) {
    try {
      // 7TV v3 requires the numeric Twitch user ID, not the username login
      const ivrRes = await fetch(`https://api.ivr.fi/v2/twitch/user?login=${encodeURIComponent(login)}`);
      if (!ivrRes.ok) return;
      const ivrData = await ivrRes.json();
      const userId = Array.isArray(ivrData) && ivrData[0] ? ivrData[0].id : null;
      if (!userId) return;

      const res = await fetch(`https://7tv.io/v3/users/twitch/${encodeURIComponent(userId)}`);
      if (!res.ok) return;
      const data = await res.json();
      const emotes = (data && data.emote_set && data.emote_set.emotes) || [];
      channelCount = registerEmotes(emotes);
      if (channelCount > 0) {
        sweepExistingChat();
        showStatus(`7TV · ${login} (${globalCount} global + ${channelCount} channel)`);
      }
    } catch (e) {}
  }

  async function loadKickChannelEmotes(slug) {
    try {
      const kickRes = await fetch(`https://kick.com/api/v2/channels/${encodeURIComponent(slug)}`);
      if (!kickRes.ok) return;
      const kickData = await kickRes.json();
      const userId = kickData && kickData.user_id;
      if (!userId) return;

      const res = await fetch(`https://7tv.io/v3/users/kick/${encodeURIComponent(userId)}`);
      if (!res.ok) return;
      const data = await res.json();
      const emotes = (data && data.emote_set && data.emote_set.emotes) || [];
      channelCount = registerEmotes(emotes);
      if (channelCount > 0) {
        sweepExistingChat();
        showStatus(`7TV · ${slug} (${globalCount} global + ${channelCount} channel)`);
      }
    } catch (e) {}
  }

  function detectChannelAndLoad() {
    const segs = location.pathname.split('/').filter(Boolean);
    const first = (segs[0] || '').toLowerCase();
    const skip = ['directory', 'settings', 'videos', 'downloads', 'jobs', 'p', 'popout', 'moderator', 'search', 'categories', 'following'];
    let channel = first;
    if ((first === 'popout' || first === 'embed') && segs[1]) channel = segs[1].toLowerCase();
    if (!channel || skip.includes(channel) || channel === lastChannel) return;
    lastChannel = channel;

    if (host.includes('kick.com')) loadKickChannelEmotes(channel);
    else loadTwitchChannelEmotes(channel);
  }

  function start() {
    injectStyles();
    loadGlobalEmotes().then(() => {
      detectChannelAndLoad();
      sweepExistingChat();
    });

    let observedTarget = null;
    const pendingNodes = new Set();
    let flushScheduled = false;

    function flushPending() {
      flushScheduled = false;
      if (emoteMap.size === 0) {
        pendingNodes.clear();
        return;
      }
      for (const added of pendingNodes) {
        if (!added.isConnected) continue;
        if (added.matches && added.matches(CHAT_SELECTORS)) {
          processElement(added);
        } else if (added.querySelectorAll) {
          added.querySelectorAll(CHAT_SELECTORS).forEach(processElement);
        }
      }
      pendingNodes.clear();
    }

    const obs = new MutationObserver(mutations => {
      if (emoteMap.size === 0) return;
      for (const m of mutations) {
        for (const added of m.addedNodes) {
          if (added.nodeType === 1) pendingNodes.add(added);
        }
      }
      if (pendingNodes.size > 0 && !flushScheduled) {
        flushScheduled = true;
        requestAnimationFrame(flushPending);
      }
    });
    function attachChatObserver() {
      const isFallbackRoot = observedTarget === document.body || observedTarget === document.documentElement;
      if (observedTarget && observedTarget.isConnected && !isFallbackRoot) return;
      const chatRoot =
        document.querySelector('.chat-scrollable-area__message-container') ||
        document.querySelector('[role="log"]') ||
        document.querySelector('#chatroom-messages');
      const target = chatRoot || document.body || document.documentElement;
      if (target && target !== observedTarget) {
        obs.disconnect();
        obs.observe(target, { childList: true, subtree: true });
        observedTarget = target;
      }
    }
    attachChatObserver();
    setInterval(attachChatObserver, 3000);

    let prevHref = location.href;
    setInterval(() => {
      if (location.href !== prevHref) {
        prevHref = location.href;
        detectChannelAndLoad();
      }
    }, 1500);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else {
    start();
  }
})();
