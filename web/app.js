(() => {
  let threads = [];
  let activeThread = null;
  let activeTurns = [];
  let busy = false;
  let sse = null;
  let authToken = null;
  let authUser = null;

  const $ = (id) => document.getElementById(id);

  function updateAuthButton(user) {
    authUser = user || null;
    const btn = $("btn-open-auth");
    if (!btn) return;
    if (authUser && authUser.email) {
      const label = authUser.email.length > 22 ? authUser.email.slice(0, 20) + "…" : authUser.email;
      btn.textContent = label;
      btn.title = `Signed in via Neon Auth (${authUser.email})`;
    } else {
      btn.textContent = "Sign in";
      btn.title = "Sign in with Magic Link, Email + Password, or Guest";
    }
  }

  async function api(path, opts = {}) {
    const headers = Object.assign({ "x-alumnx": "1" }, opts.headers || {});
    if (authToken && !headers.authorization && !headers.Authorization) {
      headers.authorization = `Bearer ${authToken}`;
    }
    const res = await fetch(path, Object.assign({ credentials: "same-origin" }, opts, { headers }));
    if (!res.ok) {
      const text = await res.text().catch(() => "");
      throw new Error(text || `HTTP ${res.status}`);
    }
    return res.json();
  }

  function safeUrl(url) {
    return typeof url === "string" && url.startsWith("https://") ? url : null;
  }

  function stageTotals(stages) {
    let input = 0, output = 0, nano = 0, fallback = false;
    for (const s of stages || []) {
      input += Number(s.input || 0);
      output += Number(s.output || 0);
      nano += Number(s.nano_usd || 0);
      if (s.fallback_used) fallback = true;
    }
    return { input, output, usd: nano / 1e9, fallback };
  }

  function formatUsd(usd) {
    return "$" + Number(usd || 0).toFixed(6);
  }

  function formatTime(isoOrMs) {
    if (!isoOrMs) return "";
    try {
      return new Date(isoOrMs).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
    } catch {
      return "";
    }
  }

  function updateRateUI(rate) {
    if (!rate) return;
    const tokPct = Math.min(100, Math.round((rate.tokens_used / Math.max(1, rate.token_limit)) * 100));
    const rpmPct = Math.min(100, Math.round((rate.rpm_used / Math.max(1, rate.rpm_limit)) * 100));
    const remK = Math.round(rate.tokens_remaining / 1000);
    $("header-rate-text").textContent = `${rate.rpm_remaining}/${rate.rpm_limit} RPM · ${remK}k tok`;
    $("rp-rpm").textContent = `${rate.rpm_remaining}/${rate.rpm_limit}`;
    $("rp-tok-bar").style.width = `${tokPct}%`;
    $("rp-tok-label").textContent = `${rate.tokens_used.toLocaleString()} / ${rate.token_limit.toLocaleString()} tokens`;

    if ($("mon-rpm-bar")) {
      $("mon-rpm-bar").style.width = `${rpmPct}%`;
      $("mon-rpm-used").textContent = `${rate.rpm_used} used / min`;
      $("mon-rpm-rem").textContent = `${rate.rpm_remaining} remaining (resets ${rate.reset_in_secs}s)`;
      $("mon-tok-bar").style.width = `${tokPct}%`;
      $("mon-tok-used").textContent = `${rate.tokens_used.toLocaleString()} used`;
      $("mon-tok-rem").textContent = `${rate.tokens_remaining.toLocaleString()} remaining`;
    }
  }

  function setView(name) {
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    document.querySelectorAll(".nav-pill[data-view]").forEach((b) => {
      b.classList.toggle("active", b.dataset.view === name);
    });
    const el = $("view-" + name);
    if (el) el.classList.add("active");
    if (name === "analytics") loadAnalytics();
    if (name === "monitor") loadMonitorSummary();
    if (name === "mcp") loadMcpLibrary();
    if (name === "vault") loadVault();
  }

  // ==================== THREADS & CHAT ====================
  function renderThreads(filter = "") {
    const list = $("thread-list");
    list.replaceChildren();
    $("thread-count-label").textContent = String(threads.length);
    const q = filter.trim().toLowerCase();
    const shown = threads.filter((t) =>
      !q || (t.title || "").toLowerCase().includes(q) || (t.preview || "").toLowerCase().includes(q)
    );
    if (!shown.length) {
      const div = document.createElement("div");
      div.className = "empty-threads";
      div.textContent = q ? "No matching threads." : "Start a conversation about Alumnx programs, fees, careers, or attach a PDF/DOCX résumé.";
      list.appendChild(div);
      return;
    }
    for (const t of shown) {
      const btn = document.createElement("button");
      btn.className = "thread-item" + (t.id === activeThread ? " active" : "");
      const top = document.createElement("div");
      top.className = "thread-top";
      const title = document.createElement("span");
      title.className = "thread-title";
      title.textContent = t.title || "Conversation";
      const meta = document.createElement("span");
      meta.className = "thread-meta";
      meta.textContent = `${t.count || 1} msg`;
      top.append(title, meta);
      const prev = document.createElement("div");
      prev.className = "thread-preview";
      prev.textContent = t.preview || "";
      btn.append(top, prev);
      btn.addEventListener("click", () => openThread(t.id));
      list.appendChild(btn);
    }
  }

  function updateThreadCostPill() {
    let inp = 0, out = 0, usd = 0;
    for (const turn of activeTurns) {
      const st = stageTotals(turn.stages);
      inp += st.input;
      out += st.output;
      usd += st.usd;
    }
    $("thread-cost-pill").textContent = `Thread: ${(inp + out).toLocaleString()} tok · ${formatUsd(usd)}`;
  }

  function renderTurn(turn) {
    const frag = document.createDocumentFragment();

    const uRow = document.createElement("div");
    uRow.className = "msg-row user";
    const uBub = document.createElement("div");
    uBub.className = "bubble";
    uBub.textContent = turn.question || "";
    const uMeta = document.createElement("div");
    uMeta.className = "bubble-meta";
    uMeta.textContent = `${formatTime(turn.created)} ✓✓`;
    uBub.appendChild(uMeta);
    uRow.appendChild(uBub);
    frag.appendChild(uRow);

    const bRow = document.createElement("div");
    bRow.className = "msg-row bot";
    const bBub = document.createElement("div");
    bBub.className = "bubble";

    const reply = turn.reply || {};
    if (reply.category || turn.category) {
      const cat = document.createElement("div");
      cat.className = "cat-pill";
      cat.textContent = reply.category || turn.category;
      bBub.appendChild(cat);
    }

    const body = document.createElement("div");
    body.textContent = reply.text || "";
    bBub.appendChild(body);

    if (reply.profile) {
      const strip = document.createElement("div");
      strip.className = "profile-strip";
      for (const sk of reply.profile.skills || []) {
        const tag = document.createElement("span");
        tag.className = "skill-tag";
        tag.textContent = sk;
        strip.appendChild(tag);
      }
      if (reply.profile.years != null) {
        const tag = document.createElement("span");
        tag.className = "skill-tag";
        tag.textContent = `${reply.profile.years} yrs exp`;
        strip.appendChild(tag);
      }
      for (const deg of reply.profile.degrees || []) {
        const tag = document.createElement("span");
        tag.className = "skill-tag";
        tag.textContent = deg;
        strip.appendChild(tag);
      }
      bBub.appendChild(strip);
    }

    if (Array.isArray(reply.links) && reply.links.length) {
      const lwrap = document.createElement("div");
      lwrap.className = "links-list";
      for (const lk of reply.links) {
        const href = safeUrl(lk.url);
        if (!href) continue;
        const a = document.createElement("a");
        a.className = "link-card";
        a.href = href;
        a.target = "_blank";
        a.rel = "noopener noreferrer";
        const t = document.createElement("div");
        t.className = "link-title";
        t.textContent = lk.title || href;
        a.appendChild(t);
        if (lk.note) {
          const n = document.createElement("div");
          n.className = "link-note";
          n.textContent = lk.note;
          a.appendChild(n);
        }
        lwrap.appendChild(a);
      }
      bBub.appendChild(lwrap);
    }

    const foot = document.createElement("div");
    foot.className = "turn-footer";
    const fb = document.createElement("div");
    fb.className = "feedback-group";
    const lbl = document.createElement("span");
    lbl.className = "fb-label";
    lbl.textContent = "Rate:";
    fb.appendChild(lbl);

    const choices = [["happy", "Happy"], ["neutral", "Neutral"], ["unhappy", "Not happy"]];
    for (const [val, label] of choices) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "fb-btn" + (turn.feedback === val ? " active" : "");
      btn.textContent = label;
      btn.addEventListener("click", async () => {
        const next = turn.feedback === val ? null : val;
        try {
          await api(`/api/feedback/${turn.id}`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ rating: next }),
          });
          turn.feedback = next;
          fb.querySelectorAll(".fb-btn").forEach((b, i) => b.classList.toggle("active", choices[i][0] === next));
        } catch (err) {
          alert("Could not save rating: " + err.message);
        }
      });
      fb.appendChild(btn);
    }

    const totals = stageTotals(turn.stages);
    const meter = document.createElement("div");
    meter.className = "meter-line";
    const fbFlag = totals.fallback ? " · Model unavailable or incomplete: local fallback used" : "";
    const aiMood = turn.sentiment ? ` · Tone: ${turn.sentiment}` : "";
    meter.textContent = `${totals.input} in / ${totals.output} out · ${formatUsd(totals.usd)} · ${turn.elapsed_ms || 0} ms${aiMood}${fbFlag}`;
    foot.append(fb, meter);
    bBub.appendChild(foot);
    bRow.appendChild(bBub);
    frag.appendChild(bRow);
    return frag;
  }

  function renderMessages() {
    const wrap = $("messages");
    wrap.replaceChildren();
    $("welcome-card").classList.toggle("hidden", activeTurns.length > 0);
    $("btn-delete-thread").classList.toggle("hidden", !activeThread);
    for (const t of activeTurns) wrap.appendChild(renderTurn(t));
    updateThreadCostPill();
    const sc = $("chat-scroll");
    sc.scrollTop = sc.scrollHeight;
  }

  async function loadSession() {
    const data = await api("/api/session");
    threads = data.threads || [];
    $("living-model-label").textContent = data.living_model || "Alumnx knowledge base";
    $("mcp-status-badge").textContent = data.jobs ? "Jobs configured" : "Add Jobs link";
    if (data.auth_user) updateAuthButton(data.auth_user);
    updateRateUI(data.rate);
    renderThreads($("thread-search").value);
  }

  async function openThread(id) {
    if (busy) return;
    activeThread = id;
    activeTurns = await api(`/api/chats/${id}`);
    const match = threads.find((t) => t.id === id);
    $("chat-title").textContent = match ? match.title : "Conversation";
    renderThreads($("thread-search").value);
    renderMessages();
    setView("chat");
  }

  function startNewChat() {
    if (busy) return;
    activeThread = null;
    activeTurns = [];
    $("chat-title").textContent = "Alumnx FDE Assistant";
    renderThreads($("thread-search").value);
    renderMessages();
    setView("chat");
    $("msg-input").focus();
  }

  function pending(question, status) {
    $("welcome-card").classList.add("hidden");
    for (const [kind, text] of [["user",question],["bot",status]]) {
      const row = document.createElement("div");
      row.className = `msg-row ${kind} pending`;
      const bubble = document.createElement("div");
      bubble.className = "bubble";
      bubble.textContent = text;
      if (kind === "bot") bubble.setAttribute("role", "status");
      row.appendChild(bubble);
      $("messages").appendChild(row);
    }
    $("chat-scroll").scrollTop = $("chat-scroll").scrollHeight;
  }

  async function sendQuestion(text) {
    if (busy || !text.trim()) return;
    busy = true;
    $("btn-send").disabled = true;
    $("btn-send").textContent = "…";
    pending(text.trim(), "Checking sources…");
    try {
      const turn = await api("/api/chat", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ thread: activeThread, question: text.trim() }),
      });
      activeThread = turn.thread;
      activeTurns.push(turn);
      if (turn.rate) updateRateUI(turn.rate);
      renderMessages();
      await loadSession();
    } catch (err) {
      renderMessages();
      $("msg-input").value = text;
      alert("Request failed: " + err.message);
    } finally {
      busy = false;
      $("btn-send").disabled = false;
      $("btn-send").textContent = "Send ↑";
    }
  }

  async function uploadResume(file) {
    if (!file || busy) return;
    if (file.size > 4 * 1024 * 1024) {
      alert("Attach a text-based PDF or DOCX résumé up to 4 MB.");
      return;
    }
    busy = true;
    $("upload-label").textContent = "Reading…";
    pending("Find jobs for my résumé", "Reading skills and checking Alumnx Jobs…");
    try {
      const headers = { "content-type": "application/octet-stream" };
      if (activeThread) headers["x-thread"] = activeThread;
      const turn = await api("/api/resume", {
        method: "POST",
        headers,
        body: await file.arrayBuffer(),
      });
      activeThread = turn.thread;
      activeTurns.push(turn);
      if (turn.rate) updateRateUI(turn.rate);
      renderMessages();
      await loadSession();
    } catch (err) {
      renderMessages();
      alert("Résumé analysis failed: " + err.message);
    } finally {
      busy = false;
      $("upload-label").textContent = "Upload résumé";
      $("resume-input").value = "";
    }
  }

  // ==================== ANALYTICS ====================
  function renderBars(container, entries, total, colorMap = {}) {
    container.replaceChildren();
    if (!entries.length || total === 0) {
      const p = document.createElement("div");
      p.className = "card-note";
      p.textContent = "No data recorded yet.";
      container.appendChild(p);
      return;
    }
    for (const [label, count] of entries) {
      const pct = Math.round((count / total) * 100);
      const row = document.createElement("div");
      row.className = "bar-row";
      const name = document.createElement("div");
      name.className = "bar-name";
      name.textContent = label;
      const track = document.createElement("div");
      track.className = "bar-track";
      const fill = document.createElement("div");
      fill.className = "bar-fill " + (colorMap[label.toLowerCase()] || "");
      fill.style.width = `${pct}%`;
      track.appendChild(fill);
      const val = document.createElement("div");
      val.className = "bar-val";
      val.textContent = `${count} (${pct}%)`;
      row.append(name, track, val);
      container.appendChild(row);
    }
  }

  async function loadAnalytics() {
    const rows = await api("/api/analytics");
    const convMap = new Map();
    const catCounts = new Map();
    const human = { happy: 0, neutral: 0, unhappy: 0 };
    const ai = { happy: 0, neutral: 0, unhappy: 0 };
    let totIn = 0, totOut = 0, totUsd = 0, totMs = 0;

    for (const r of rows) {
      const st = stageTotals(r.stages);
      totIn += st.input; totOut += st.output; totUsd += st.usd; totMs += Number(r.elapsed_ms || 0);
      const cat = r.category || "General";
      catCounts.set(cat, (catCounts.get(cat) || 0) + 1);
      if (r.feedback && r.feedback in human) human[r.feedback]++;
      if (r.sentiment && r.sentiment in ai) ai[r.sentiment]++;

      const c = convMap.get(r.thread) || { thread: r.thread, turns: 0, cats: new Set(), input: 0, output: 0, usd: 0, human: [], ai: [] };
      c.turns++; c.cats.add(cat); c.input += st.input; c.output += st.output; c.usd += st.usd;
      if (r.feedback) c.human.push(r.feedback);
      if (r.sentiment) c.ai.push(r.sentiment);
      convMap.set(r.thread, c);
    }

    $("kpi-threads").textContent = String(convMap.size);
    $("kpi-turns").textContent = String(rows.length);
    $("kpi-tokens").textContent = `${totIn.toLocaleString()} / ${totOut.toLocaleString()}`;
    $("kpi-cost").textContent = formatUsd(totUsd);
    $("kpi-latency").textContent = rows.length ? `${Math.round(totMs / rows.length)} ms` : "0 ms";

    const moodColors = { happy: "happy", neutral: "neutral", "not happy": "unhappy" };
    renderBars($("human-bars"), [["Happy", human.happy], ["Neutral", human.neutral], ["Not happy", human.unhappy]], human.happy + human.neutral + human.unhappy, moodColors);
    renderBars($("ai-bars"), [["Happy", ai.happy], ["Neutral", ai.neutral], ["Not happy", ai.unhappy]], ai.happy + ai.neutral + ai.unhappy, moodColors);
    renderBars($("category-bars"), Array.from(catCounts.entries()).sort((a, b) => b[1] - a[1]), rows.length);

    const cBody = $("conv-table-body");
    cBody.replaceChildren();
    for (const c of convMap.values()) {
      const tr = document.createElement("tr");
      const meta = threads.find((t) => t.id === c.thread);
      const title = meta ? meta.title : c.thread.slice(0, 8);
      [title.slice(0, 34), String(c.turns), Array.from(c.cats).join(", "), String(c.input), String(c.output), formatUsd(c.usd), c.human.length ? c.human.join(", ") : "Unrated", c.ai.length ? c.ai.join(", ") : "—"]
        .forEach((txt, i) => {
          const td = document.createElement("td");
          if (i >= 3 && i <= 5) td.className = "mono-cell";
          td.textContent = txt;
          tr.appendChild(td);
        });
      cBody.appendChild(tr);
    }

    const qBody = $("query-table-body");
    qBody.replaceChildren();
    for (const r of rows.slice(0, 40)) {
      const st = stageTotals(r.stages);
      const stageDesc = (r.stages || []).map((s) => `${s.stage || "Stage"} · ${s.model || "—"} · ${s.input || 0} in / ${s.output || 0} out · ${formatUsd((s.nano_usd || 0)/1e9)}${Array.isArray(s.retrieved_ids) ? ` · KB: ${s.retrieved_ids.join(", ") || "no match"}` : ""}`).join("\n");
      const tr = document.createElement("tr");
      [r.created || "", r.category || "General", stageDesc || "—", `${st.input + st.output}`, formatUsd(st.usd), `${r.elapsed_ms || 0} ms`, r.feedback ? `Human: ${r.feedback}` : "Not rated", r.sentiment ? `AI: ${r.sentiment}` : "—"]
        .forEach((txt, i) => {
          const td = document.createElement("td");
          if (i === 0 || (i >= 3 && i <= 5)) td.className = "mono-cell";
          td.textContent = txt;
          tr.appendChild(td);
        });
      qBody.appendChild(tr);
    }
  }

  // ==================== LIVE API MONITOR & SSE STREAM ====================
  function prependLiveEvent(ev) {
    // Update right mini-feed
    const feed = $("rp-live-feed");
    if (feed.querySelector(".rp-empty")) feed.replaceChildren();
    const item = document.createElement("div");
    item.className = "feed-item";
    const top = document.createElement("div");
    top.className = "feed-top";
    top.textContent = `${ev.method} ${ev.route} · ${ev.status}`;
    const sub = document.createElement("div");
    sub.className = "feed-sub";
    sub.textContent = `${ev.model} · ${ev.latency_ms}ms · ${ev.input_tokens + ev.output_tokens} tok`;
    item.append(top, sub);
    feed.prepend(item);
    while (feed.children.length > 14) feed.lastChild.remove();

    // Update Live Monitor table
    const tbody = $("live-events-body");
    if (tbody) {
      const tr = document.createElement("tr");
      [
        formatTime(ev.ts_ms),
        `${ev.method} ${ev.route}`,
        String(ev.status),
        ev.provider || "—",
        ev.model || "—",
        ev.fallback_used ? "YES" : "Primary",
        `${ev.input_tokens} / ${ev.output_tokens}`,
        formatUsd((ev.nano_usd || 0) / 1e9),
        `${ev.latency_ms} ms`,
      ].forEach((txt, i) => {
        const td = document.createElement("td");
        if (i === 0 || i === 2 || i >= 6) td.className = "mono-cell";
        td.textContent = txt;
        tr.appendChild(td);
      });
      tbody.prepend(tr);
      while (tbody.children.length > 50) tbody.lastChild.remove();
    }
  }

  async function loadMonitorSummary() {
    const data = await api("/api/monitor/summary");
    updateRateUI(data.rate);
    const t = data.totals || {};
    $("mon-calls").textContent = String(t.calls || 0);
    $("mon-errors").textContent = String(t.errors || 0);
    $("mon-fallbacks").textContent = String(t.fallbacks || 0);
    $("mon-lat").textContent = `${t.p50_ms || 0} / ${t.p95_ms || 0} ms`;
    $("mon-usd").textContent = formatUsd((t.nano_usd || 0) / 1e9);

    const tbody = $("live-events-body");
    tbody.replaceChildren();
    for (const ev of (data.recent || []).slice().reverse()) {
      prependLiveEvent(ev);
    }
  }

  function connectSse() {
    if (sse) return;
    sse = new EventSource("/api/monitor/stream");
    sse.addEventListener("api_event", (e) => {
      try {
        const ev = JSON.parse(e.data);
        prependLiveEvent(ev);
      } catch {}
    });
    sse.onerror = () => {
      const pill = $("sse-status-pill");
      if (pill) pill.textContent = "SSE Reconnecting...";
    };
    sse.onopen = () => {
      const pill = $("sse-status-pill");
      if (pill) {
        pill.replaceChildren();
        const dot = document.createElement("span");
        dot.className = "pulse-dot";
        pill.append(dot, document.createTextNode(" SSE Live"));
      }
    };
  }

  // ==================== MCP LIBRARY ====================
  async function loadMcpLibrary() {
    const data = await api("/api/mcp/library");
    const grid = $("mcp-grid");
    grid.replaceChildren();
    for (const s of data.servers || []) {
      const card = document.createElement("div");
      card.className = "mcp-card";

      const head = document.createElement("div");
      head.className = "card-head";
      const h = document.createElement("h2");
      h.textContent = s.name;
      const badge = document.createElement("span");
      badge.className = "pill-tag " + (s.configured ? "green" : "ember");
      badge.textContent = s.source;
      head.append(h, badge);

      const host = document.createElement("div");
      host.className = "mcp-host";
      host.textContent = s.host;

      const priv = document.createElement("p");
      priv.className = "card-note";
      priv.textContent = s.privacy;

      const tools = document.createElement("div");
      tools.className = "mcp-tools";
      for (const t of s.allowed_tools || []) {
        const sp = document.createElement("span");
        sp.className = "tool-badge";
        sp.textContent = t;
        tools.appendChild(sp);
      }
      for (const b of s.blocked_tools || []) {
        const sp = document.createElement("span");
        sp.className = "tool-badge blocked";
        sp.textContent = b + " (blocked)";
        tools.appendChild(sp);
      }

      const probeBox = document.createElement("div");
      probeBox.className = "probe-output hidden";

      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn-outline";
      btn.textContent = "Test connection";
      btn.addEventListener("click", async () => {
        btn.disabled = true;
        btn.textContent = "Probing...";
        try {
          const res = await api("/api/mcp/probe", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ server_id: s.id }),
          });
          probeBox.textContent = res.reachable
            ? `✓ Reachable (${res.protocol_version}, ${res.latency_ms} ms)\nTools: ${(res.tools || []).join(", ") || "none"}`
            : `✗ ${res.note}`;
          probeBox.classList.remove("hidden");
        } catch (err) {
          probeBox.textContent = "Error: " + err.message;
          probeBox.classList.remove("hidden");
        } finally {
          btn.disabled = false;
          btn.textContent = "Test connection";
        }
      });

      card.append(head, host, priv, tools, btn, probeBox);
      grid.appendChild(card);
    }
  }

  // ==================== ENCRYPTED USER API KEY VAULT ====================
  async function loadVault() {
    const data = await api("/api/keys");
    const mat = $("env-matrix");
    mat.replaceChildren();
    for (const [k, ok] of Object.entries(data.server_env_status || {})) {
      const row = document.createElement("div");
      row.className = "env-row";
      const name = document.createElement("span");
      name.textContent = k;
      const st = document.createElement("span");
      st.className = "pill-tag " + (ok ? "green" : "");
      st.textContent = ok ? "SERVER-ONLY ACTIVE" : "UNSET (OPTIONAL)";
      row.append(name, st);
      mat.appendChild(row);
    }

    const tbody = $("vault-table-body");
    tbody.replaceChildren();
    const list = data.user_keys || [];
    if (!list.length) {
      const tr = document.createElement("tr");
      const td = document.createElement("td");
      td.colSpan = 6;
      td.textContent = "No user-supplied keys stored yet. Add your personal Alumnx MCP URL or BYOK key above.";
      tr.appendChild(td);
      tbody.appendChild(tr);
      return;
    }
    for (const item of list) {
      const tr = document.createElement("tr");
      [item.provider, item.label, item.key_hint, item.enabled ? "Encrypted Active" : "Disabled", item.updated].forEach((txt, i) => {
        const td = document.createElement("td");
        if (i === 0 || i === 2 || i === 4) td.className = "mono-cell";
        td.textContent = txt;
        tr.appendChild(td);
      });
      const actTd = document.createElement("td");
      const del = document.createElement("button");
      del.className = "btn-outline danger";
      del.textContent = "Delete";
      del.addEventListener("click", async () => {
        await api(`/api/keys/${item.id}`, { method: "DELETE" });
        await loadVault();
        await loadSession();
      });
      actTd.appendChild(del);
      tr.appendChild(actTd);
      tbody.appendChild(tr);
    }
  }

  // ==================== EVENT WIRING ====================
  document.querySelectorAll(".nav-pill[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => setView(btn.dataset.view));
  });
  $("btn-toggle-right").addEventListener("click", () => {
    $("workspace-body").classList.toggle("right-collapsed");
  });
  $("btn-new-mobile").addEventListener("click", startNewChat);
  $("btn-new-chat").addEventListener("click", startNewChat);
  $("thread-search").addEventListener("input", (e) => renderThreads(e.target.value));
  $("btn-refresh-analytics").addEventListener("click", loadAnalytics);
  $("btn-refresh-monitor").addEventListener("click", loadMonitorSummary);
  $("btn-refresh-mcp").addEventListener("click", loadMcpLibrary);

  $("btn-delete-thread").addEventListener("click", async () => {
    if (busy || !activeThread || !confirm("Delete this encrypted conversation permanently from Neon Postgres?")) return;
    await api(`/api/chats/${activeThread}`, { method: "DELETE" });
    startNewChat();
    await loadSession();
  });

  $("composer").addEventListener("submit", (e) => {
    e.preventDefault();
    if (busy) return;
    const val = $("msg-input").value;
    $("msg-input").value = "";
    sendQuestion(val);
  });
  $("msg-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      $("composer").requestSubmit();
    }
  });
  document.querySelectorAll(".prompt-chip").forEach((chip) => {
    chip.addEventListener("click", () => sendQuestion(chip.dataset.q));
  });
  $("btn-attach").addEventListener("click", () => $("resume-input").click());
  $("resume-input").addEventListener("change", (e) => uploadResume(e.target.files?.[0]));

  // Vault save form
  $("vault-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const notice = $("vault-notice");
    notice.classList.add("hidden");
    try {
      const res = await api("/api/keys", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          provider: $("vault-provider").value,
          label: $("vault-label").value,
          secret: $("vault-secret").value,
        }),
      });
      $("vault-secret").value = "";
      notice.className = "notice-box";
      notice.textContent = `Saved ${res.saved.provider} (${res.saved.key_hint}) encrypted with AES-256-GCM inside user_api_keys.`;
      notice.classList.remove("hidden");
      await loadVault();
      await loadSession();
    } catch (err) {
      notice.className = "notice-box err";
      notice.textContent = "Could not save key: " + err.message;
      notice.classList.remove("hidden");
    }
  });

  // Main Authentication Card (AlumnxAuth modal)
  const authHandlers = {
    onSubmit: async (d) => {
      const email = (d.email || "").trim();
      const mode = d.mode || d.method || "magic";
      if (mode === "magic") {
        const res = await api("/api/auth/magic-link", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ email, topic: (d.topic || "").trim() }),
        });
        loadMonitorSummary().catch(() => {});
        return res.message || "15-minute Magic Link sent and follow-up encrypted.";
      }
      if (mode === "password" || mode === "signin") {
        const res = await api("/api/auth/email-signin", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ email, password: d.password || "" }),
        });
        if (!res.ok) throw new Error(res.error || "Sign-in failed.");
        if (typeof res.jwt === "string" && res.jwt.split(".").length === 3) authToken = res.jwt;
        updateAuthButton(res.user || { email });
        await loadSession().catch(() => {});
        loadMonitorSummary().catch(() => {});
        return `Signed in via Neon Auth (${(res.user && res.user.email) || email}).`;
      }
      throw new Error("Unsupported authentication mode.");
    },
    onGuest: async () => {
      authToken = null;
      updateAuthButton(null);
      await loadSession();
      if (window.AlumnxAuth) window.AlumnxAuth.close();
    },
  };

  function openAuthCard() {
    if (window.AlumnxAuth) window.AlumnxAuth.open(authHandlers);
  }

  $("btn-open-auth").addEventListener("click", openAuthCard);

  // Boot
  loadSession()
    .then(() => {
      connectSse();
      loadMonitorSummary().catch(() => {});
      if (window.location.hash === "#auth") openAuthCard();
    })
    .catch((err) => {
      $("header-rate-text").textContent = "Offline: " + err.message;
    });
})();