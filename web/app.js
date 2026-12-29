(() => {
  const API_BASE = "";
  let threads = [];
  let activeThread = null;
  let activeTurns = [];
  let busy = false;

  const $ = (id) => document.getElementById(id);

  async function api(path, opts = {}) {
    const headers = Object.assign({ "x-alumnx": "1" }, opts.headers || {});
    const res = await fetch(API_BASE + path, Object.assign({ credentials: "same-origin" }, opts, { headers }));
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
    let input = 0, output = 0, nano = 0;
    for (const s of stages || []) {
      input += Number(s.input || 0);
      output += Number(s.output || 0);
      nano += Number(s.nano_usd || 0);
    }
    return { input, output, usd: nano / 1e9 };
  }

  function formatUsd(usd) {
    return "$" + Number(usd || 0).toFixed(6);
  }

  function formatTime(iso) {
    if (!iso) return "";
    try {
      return new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    } catch {
      return "";
    }
  }

  function setView(name) {
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    document.querySelectorAll(".nav-tab[data-view]").forEach((b) => {
      b.classList.toggle("active", b.dataset.view === name);
    });
    const el = $("view-" + name);
    if (el) el.classList.add("active");
    if (name === "analytics") loadAnalytics();
  }

  function renderThreads(filter = "") {
    const list = $("thread-list");
    list.replaceChildren();
    const q = filter.trim().toLowerCase();
    const shown = threads.filter((t) =>
      !q || (t.title || "").toLowerCase().includes(q) || (t.preview || "").toLowerCase().includes(q)
    );
    if (!shown.length) {
      const div = document.createElement("div");
      div.className = "empty-threads";
      div.textContent = q ? "No matching conversations." : "No conversations yet. Ask about programs, fees, careers, or upload a résumé.";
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
    $("thread-cost-pill").textContent = `Thread: ${inp + out} tok (${inp} in / ${out} out) · ${formatUsd(usd)}`;
  }

  function renderTurn(turn) {
    const frag = document.createDocumentFragment();

    // User bubble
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

    // Bot bubble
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

    // Non-PII resume profile strip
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

    // Citations / Job Links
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

    // Feedback + Per-query token & cost footer
    const foot = document.createElement("div");
    foot.className = "turn-footer";

    const fb = document.createElement("div");
    fb.className = "feedback-group";
    const lbl = document.createElement("span");
    lbl.className = "fb-label";
    lbl.textContent = "Rate:";
    fb.appendChild(lbl);

    const choices = [
      ["happy", "Happy"],
      ["neutral", "Neutral"],
      ["unhappy", "Not happy"],
    ];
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
          fb.querySelectorAll(".fb-btn").forEach((b, i) => {
            b.classList.toggle("active", choices[i][0] === next);
          });
        } catch (err) {
          alert("Could not save rating: " + err.message);
        }
      });
      fb.appendChild(btn);
    }

    const totals = stageTotals(turn.stages);
    const meter = document.createElement("div");
    meter.className = "meter-line";
    const aiMood = turn.sentiment ? ` · AI mood: ${turn.sentiment}` : "";
    meter.textContent = `${totals.input} in / ${totals.output} out · ${formatUsd(totals.usd)} · ${turn.elapsed_ms || 0} ms${aiMood}`;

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
    for (const t of activeTurns) {
      wrap.appendChild(renderTurn(t));
    }
    updateThreadCostPill();
    const sc = $("chat-scroll");
    sc.scrollTop = sc.scrollHeight;
  }

  async function loadSession() {
    const data = await api("/api/session");
    threads = data.threads || [];
    const mcpPill = $("mcp-pill");
    mcpPill.textContent = data.jobs ? "Jobs MCP: Live" : "Jobs MCP: Add URL";
    mcpPill.classList.toggle("live", Boolean(data.jobs));
    $("crypto-pill").textContent = `${data.encryption || "AES-256-GCM"} + RLS`;
    renderThreads($("thread-search").value);
  }

  async function openThread(id) {
    activeThread = id;
    activeTurns = await api(`/api/chats/${id}`);
    const match = threads.find((t) => t.id === id);
    $("chat-title").textContent = match ? match.title : "Conversation";
    renderThreads($("thread-search").value);
    renderMessages();
    setView("chat");
  }

  function startNewChat() {
    activeThread = null;
    activeTurns = [];
    $("chat-title").textContent = "Alumnx FDE Assistant";
    renderThreads($("thread-search").value);
    renderMessages();
    setView("chat");
    $("msg-input").focus();
  }

  async function sendQuestion(text) {
    if (busy || !text.trim()) return;
    busy = true;
    $("btn-send").disabled = true;
    $("btn-send").textContent = "...";
    try {
      const turn = await api("/api/chat", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ thread: activeThread, question: text.trim() }),
      });
      activeThread = turn.thread;
      activeTurns.push(turn);
      renderMessages();
      await loadSession();
    } catch (err) {
      alert("Request failed: " + err.message);
    } finally {
      busy = false;
      $("btn-send").disabled = false;
      $("btn-send").textContent = "Send";
    }
  }

  async function uploadResume(file) {
    if (!file || busy) return;
    if (file.size > 4 * 1024 * 1024) {
      alert("Please attach a PDF or DOCX résumé up to 4 MB.");
      return;
    }
    busy = true;
    $("btn-attach").textContent = "Parsing...";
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
      renderMessages();
      await loadSession();
    } catch (err) {
      alert("Résumé analysis failed: " + err.message);
    } finally {
      busy = false;
      $("btn-attach").textContent = "📎 Résumé";
      $("resume-input").value = "";
    }
  }

  function renderBars(container, entries, total, colorMap = {}) {
    container.replaceChildren();
    if (!entries.length || total === 0) {
      const p = document.createElement("div");
      p.className = "panel-note";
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
      totIn += st.input;
      totOut += st.output;
      totUsd += st.usd;
      totMs += Number(r.elapsed_ms || 0);

      const cat = r.category || "General";
      catCounts.set(cat, (catCounts.get(cat) || 0) + 1);
      if (r.feedback && r.feedback in human) human[r.feedback]++;
      if (r.sentiment && r.sentiment in ai) ai[r.sentiment]++;

      const c = convMap.get(r.thread) || {
        thread: r.thread,
        turns: 0,
        cats: new Set(),
        input: 0,
        output: 0,
        usd: 0,
        human: [],
        ai: [],
      };
      c.turns++;
      c.cats.add(cat);
      c.input += st.input;
      c.output += st.output;
      c.usd += st.usd;
      if (r.feedback) c.human.push(r.feedback);
      if (r.sentiment) c.ai.push(r.sentiment);
      convMap.set(r.thread, c);
    }

    $("kpi-threads").textContent = String(convMap.size);
    $("kpi-turns").textContent = String(rows.length);
    $("kpi-tokens").textContent = `${totIn.toLocaleString()} / ${totOut.toLocaleString()}`;
    $("kpi-cost").textContent = formatUsd(totUsd);
    $("kpi-latency").textContent = rows.length ? `${Math.round(totMs / rows.length)} ms` : "0 ms";

    const humanTotal = human.happy + human.neutral + human.unhappy;
    const aiTotal = ai.happy + ai.neutral + ai.unhappy;
    const moodColors = { happy: "happy", neutral: "neutral", "not happy": "unhappy" };
    renderBars(
      $("human-bars"),
      [["Happy", human.happy], ["Neutral", human.neutral], ["Not happy", human.unhappy]],
      humanTotal,
      moodColors
    );
    renderBars(
      $("ai-bars"),
      [["Happy", ai.happy], ["Neutral", ai.neutral], ["Not happy", ai.unhappy]],
      aiTotal,
      moodColors
    );
    const catSorted = Array.from(catCounts.entries()).sort((a, b) => b[1] - a[1]);
    renderBars($("category-bars"), catSorted, rows.length);

    // Conversation rollup table
    const cBody = $("conv-table-body");
    cBody.replaceChildren();
    for (const c of convMap.values()) {
      const tr = document.createElement("tr");
      const meta = threads.find((t) => t.id === c.thread);
      const title = meta ? meta.title : c.thread.slice(0, 8);
      const cells = [
        title.slice(0, 36),
        String(c.turns),
        Array.from(c.cats).join(", "),
        String(c.input),
        String(c.output),
        formatUsd(c.usd),
        c.human.length ? c.human.join(", ") : "Unrated",
        c.ai.length ? c.ai.join(", ") : "—",
      ];
      cells.forEach((txt, i) => {
        const td = document.createElement("td");
        if (i >= 3 && i <= 5) td.className = "mono-cell";
        td.textContent = txt;
        tr.appendChild(td);
      });
      cBody.appendChild(tr);
    }

    // Query-level audit table
    const qBody = $("query-table-body");
    qBody.replaceChildren();
    for (const r of rows.slice(0, 40)) {
      const st = stageTotals(r.stages);
      const stageDesc = (r.stages || [])
        .map((s) => `${s.stage || "Stage"} (${s.input || 0}/${s.output || 0})`)
        .join(" + ");
      const tr = document.createElement("tr");
      const cells = [
        r.created || "",
        r.category || "General",
        stageDesc || "—",
        `${st.input + st.output}`,
        formatUsd(st.usd),
        `${r.elapsed_ms || 0} ms`,
        r.feedback ? `Human: ${r.feedback}` : "Not rated",
        r.sentiment ? `AI: ${r.sentiment}` : "—",
      ];
      cells.forEach((txt, i) => {
        const td = document.createElement("td");
        if (i === 0 || (i >= 3 && i <= 5)) td.className = "mono-cell";
        td.textContent = txt;
        tr.appendChild(td);
      });
      qBody.appendChild(tr);
    }
  }

  // Event wiring
  document.querySelectorAll(".nav-tab[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => setView(btn.dataset.view));
  });
  $("btn-new-chat").addEventListener("click", startNewChat);
  $("thread-search").addEventListener("input", (e) => renderThreads(e.target.value));
  $("btn-refresh-analytics").addEventListener("click", loadAnalytics);

  $("btn-delete-thread").addEventListener("click", async () => {
    if (!activeThread || !confirm("Delete this conversation permanently from Neon Postgres?")) return;
    await api(`/api/chats/${activeThread}`, { method: "DELETE" });
    startNewChat();
    await loadSession();
  });

  $("composer").addEventListener("submit", (e) => {
    e.preventDefault();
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

  // Optional Neon Auth Email Follow-Up modal
  $("btn-open-auth").addEventListener("click", () => {
    $("auth-result").classList.add("hidden");
    $("auth-modal").classList.remove("hidden");
  });
  $("btn-close-auth").addEventListener("click", () => $("auth-modal").classList.add("hidden"));
  $("auth-modal").addEventListener("click", (e) => {
    if (e.target === $("auth-modal")) $("auth-modal").classList.add("hidden");
  });
  $("auth-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const btn = $("btn-send-magic");
    btn.disabled = true;
    try {
      const res = await api("/api/auth/magic-link", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          email: $("auth-email").value,
          topic: $("auth-topic").value,
        }),
      });
      const box = $("auth-result");
      box.textContent = res.message || "Follow-up saved.";
      box.classList.remove("hidden");
    } catch (err) {
      alert("Follow-up failed: " + err.message);
    } finally {
      btn.disabled = false;
    }
  });

  loadSession().catch((err) => {
    $("status-line").textContent = "Backend error: " + err.message;
  });
})();
