(() => {
  const state = {
    view: "upgrades",
    rowsByView: { upgrades: [], search: [], installed: [], pins: [] },
    checkedIds: new Set(),
    activeJobId: null,
    pollTimer: null,
    eventSource: null,
    logOffset: 0,
    pendingAction: null,
    lastModalTrigger: null,
    loadAbort: null,
  };

  const els = {
    pkgBody: document.getElementById("pkgBody"),
    masterCheck: document.getElementById("masterCheck"),
    selectionBadgeText: document.getElementById("selectionBadgeText"),
    searchInput: document.getElementById("searchInput"),
    tableFilter: document.getElementById("tableFilter"),
    cmdPreview: document.getElementById("cmdPreview"),
    consoleLog: document.getElementById("consoleLog"),
    jobStatus: document.getElementById("jobStatus"),
    progressFill: document.getElementById("progressFill"),
    progressText: document.getElementById("progressText"),
    btnStopJob: document.getElementById("btnStopJob"),
    deepPanel: document.getElementById("deepOptionsPanel"),
    deepActivePill: document.getElementById("deepActivePill"),
    colExtraHeader: document.getElementById("colExtraHeader"),
    confirmBar: document.getElementById("confirmBar"),
    confirmMsg: document.getElementById("confirmMsg"),
  };

  function collectDeeperOptions() {
    return {
      force: document.getElementById("optForce").checked,
      silent: document.getElementById("optSilent").checked,
      accept_agreements: document.getElementById("optAgreements").checked,
      include_unknown: document.getElementById("optIncludeUnknown").checked,
      disable_interactivity: document.getElementById("optDisablePrompt").checked,
      allow_reboot: document.getElementById("optAllowReboot").checked,
      exact: document.getElementById("optExact").checked,
      scope: document.getElementById("optScope").value,
      architecture: document.getElementById("optArch").value,
      source: document.getElementById("optSource").value,
      purge: document.getElementById("optPurge").checked,
      all_versions: document.getElementById("optAllVersions").checked,
      version: document.getElementById("optVersion").value.trim(),
      location: document.getElementById("optLocation").value.trim(),
      override: document.getElementById("optOverride").value.trim(),
    };
  }

  function applyPreset(name) {
    const isForce = name === "force" || name === "purge";
    document.getElementById("optForce").checked = isForce;
    document.getElementById("optSilent").checked = true;
    document.getElementById("optAgreements").checked = true;
    document.getElementById("optIncludeUnknown").checked = true;
    document.getElementById("optDisablePrompt").checked = name !== "safe";
    document.getElementById("optPurge").checked = name !== "safe";
    document.getElementById("optAllVersions").checked = name !== "safe";
    document.getElementById("optScope").value = name === "force" ? "machine" : "";
    refreshPreview();
  }

  function escapeHtml(text) {
    const div = document.createElement("div");
    div.textContent = text || "";
    return div.innerHTML;
  }

  function visibleRows() {
    const q = els.tableFilter.value.trim().toLowerCase();
    const rows = state.rowsByView[state.view] || [];
    if (!q) return rows;
    return rows.filter(
      (r) =>
        (r.name || "").toLowerCase().includes(q) ||
        (r.id || "").toLowerCase().includes(q)
    );
  }

  function updateBadges() {
    document.getElementById("upCount").textContent = state.rowsByView.upgrades.length;
    document.getElementById("searchCount").textContent = state.rowsByView.search.length;
    document.getElementById("instCount").textContent = state.rowsByView.installed.length;
    document.getElementById("pinsCount").textContent = state.rowsByView.pins.length;
    els.selectionBadgeText.textContent = `${state.checkedIds.size} Checked`;

    const opts = collectDeeperOptions();
    const modeTag = opts.force ? "Force" : "Safe";
    const extras = [opts.scope, opts.architecture, opts.source, opts.location ? "loc" : ""]
      .filter(Boolean).length;
    els.deepActivePill.textContent = extras ? `${modeTag}+${extras}` : modeTag;
  }

  function renderTable() {
    updateBadges();
    const rows = visibleRows();
    els.colExtraHeader.textContent = state.view === "search" ? "Match" : "Available";

    if (!rows.length) {
      els.pkgBody.innerHTML =
        '<tr><td colspan="7" class="empty-msg">No matching packages in this tab. Search above or click Refresh.</td></tr>';
      els.masterCheck.checked = false;
      return;
    }

    els.pkgBody.innerHTML = rows
      .map((r) => {
        const isChk = state.checkedIds.has(r.id);
        const extra = state.view === "search" ? r.match : r.available;
        const extraHtml =
          state.view !== "search" && extra
            ? `<span class="ver-new">${escapeHtml(extra)}</span>`
            : escapeHtml(extra || "-");
        const srcName = r.source || "local";
        const srcCls = srcName === "msstore" ? "src-pill src-msstore" : "src-pill";
        return `<tr class="${isChk ? "checked-row" : ""}">
          <td class="col-chk"><input type="checkbox" class="row-chk" data-id="${escapeHtml(r.id)}" aria-label="Select ${escapeHtml(r.id)}" ${isChk ? "checked" : ""} /></td>
          <td title="${escapeHtml(r.name)}"><strong>${escapeHtml(r.name)}</strong></td>
          <td title="${escapeHtml(r.id)}"><code>${escapeHtml(r.id)}</code></td>
          <td title="${escapeHtml(r.version)}">${escapeHtml(r.version)}</td>
          <td title="${escapeHtml(extra || "-")}">${extraHtml}</td>
          <td><span class="${srcCls}">${escapeHtml(srcName)}</span></td>
          <td class="col-info"><button class="mini-btn mini-blue info-btn" data-id="${escapeHtml(r.id)}" type="button">Details</button></td>
        </tr>`;
      })
      .join("");

    els.masterCheck.checked = rows.every((r) => state.checkedIds.has(r.id));
  }

  function appendLog(line) {
    els.consoleLog.textContent += `\n${line}`;
    els.consoleLog.scrollTop = els.consoleLog.scrollHeight;
  }

  async function refreshPreview(previewAction = null) {
    updateBadges();
    const pkgs = Array.from(state.checkedIds);
    const fallbackAction =
      state.view === "search" ? "install" : state.view === "installed" ? "uninstall" : "update-all";
    const action = previewAction || fallbackAction;
    if (["install", "force-install", "uninstall", "force-uninstall"].includes(action) && pkgs.length === 0) {
      els.cmdPreview.textContent = `Check 1+ packages to preview "${action}"...`;
      return;
    }
    try {
      const res = await fetch("/api/preview", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ action, packages: pkgs, options: collectDeeperOptions() }),
      });
      const data = await res.json();
      els.cmdPreview.textContent = res.ok && data.commands
        ? data.commands.join("  ;  ")
        : data.error || "Invalid option";
    } catch {
      els.cmdPreview.textContent = "Server unreachable.";
    }
  }

  async function fetchJson(url, opts = undefined) {
    const res = await fetch(url, opts);
    let data = {};
    try { data = await res.json(); } catch { /* ignore non-json */ }
    if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
    return data;
  }

  function saveUiPrefs() {
    try {
      localStorage.setItem("wgpro_opts", JSON.stringify(collectDeeperOptions()));
      localStorage.setItem("wgpro_deep_open", els.deepPanel.classList.contains("collapsed") ? "0" : "1");
    } catch { /* ignore quota */ }
  }

  function restoreUiPrefs() {
    try {
      if (localStorage.getItem("wgpro_deep_open") === "1") {
        els.deepPanel.classList.remove("collapsed");
        document.getElementById("btnToggleDeep").setAttribute("aria-expanded", "true");
      }
      const saved = JSON.parse(localStorage.getItem("wgpro_opts") || "null");
      if (!saved) return;
      const map = {
        optForce: "force", optSilent: "silent", optAgreements: "accept_agreements",
        optIncludeUnknown: "include_unknown", optDisablePrompt: "disable_interactivity",
        optAllowReboot: "allow_reboot", optExact: "exact", optPurge: "purge", optAllVersions: "all_versions",
      };
      for (const [id, key] of Object.entries(map)) {
        if (typeof saved[key] === "boolean") document.getElementById(id).checked = saved[key];
      }
      if (typeof saved.scope === "string") document.getElementById("optScope").value = saved.scope;
      if (typeof saved.architecture === "string") document.getElementById("optArch").value = saved.architecture;
      if (typeof saved.source === "string") document.getElementById("optSource").value = saved.source;
      if (typeof saved.version === "string") document.getElementById("optVersion").value = saved.version;
      if (typeof saved.location === "string") document.getElementById("optLocation").value = saved.location;
      if (typeof saved.override === "string") document.getElementById("optOverride").value = saved.override;
    } catch { /* ignore invalid saved state */ }
  }

  async function loadUpgrades() {
    els.pkgBody.innerHTML = '<tr><td colspan="7" class="empty-msg">Checking winget upgrades...</td></tr>';
    try {
      if (state.loadAbort) state.loadAbort.abort();
      state.loadAbort = new AbortController();
      const unk = document.getElementById("optIncludeUnknown").checked ? "1" : "0";
      const data = await fetchJson(`/api/upgrades?unknown=${unk}`, { signal: state.loadAbort.signal });
      state.rowsByView.upgrades = data.rows || [];
      if (state.view === "upgrades") renderTable(); else updateBadges();
    } catch (err) {
      if (err.name !== "AbortError") {
        els.pkgBody.innerHTML = `<tr><td colspan="7" class="empty-msg">Load failed: ${escapeHtml(err.message)}</td></tr>`;
      }
    }
  }

  async function loadInstalled(query = "") {
    els.pkgBody.innerHTML = '<tr><td colspan="7" class="empty-msg">Loading installed packages...</td></tr>';
    try {
      if (state.loadAbort) state.loadAbort.abort();
      state.loadAbort = new AbortController();
      const data = await fetchJson(`/api/installed?q=${encodeURIComponent(query)}`, { signal: state.loadAbort.signal });
      state.rowsByView.installed = data.rows || [];
      if (state.view === "installed") renderTable(); else updateBadges();
    } catch (err) {
      if (err.name !== "AbortError") appendLog(`Installed list error: ${err.message}`);
    }
  }

  async function loadPins() {
    els.pkgBody.innerHTML = '<tr><td colspan="7" class="empty-msg">Loading pinned packages...</td></tr>';
    try {
      const data = await fetchJson("/api/pins");
      state.rowsByView.pins = data.rows || [];
      if (state.view === "pins") renderTable(); else updateBadges();
    } catch (err) {
      appendLog(`Pins list error: ${err.message}`);
    }
  }

  async function runSearch() {
    const q = els.searchInput.value.trim();
    if (!q) {
      els.searchInput.focus();
      return;
    }
    switchView("search");
    els.pkgBody.innerHTML = '<tr><td colspan="7" class="empty-msg">Searching Winget catalog...</td></tr>';
    const opts = collectDeeperOptions();
    const count = document.getElementById("optCount").value;
    const url = `/api/search?q=${encodeURIComponent(q)}&exact=${opts.exact ? 1 : 0}&source=${encodeURIComponent(opts.source)}&count=${count}`;
    const res = await fetch(url);
    const data = await res.json();
    if (!res.ok) {
      appendLog(`Search error: ${data.error}`);
      return;
    }
    state.rowsByView.search = data.rows || [];
    els.cmdPreview.textContent = data.command || "";
    renderTable();
  }

  function switchView(view) {
    state.view = view;
    document.getElementById("tabUpgrades").classList.toggle("active", view === "upgrades");
    document.getElementById("tabSearch").classList.toggle("active", view === "search");
    document.getElementById("tabInstalled").classList.toggle("active", view === "installed");
    document.getElementById("tabPins").classList.toggle("active", view === "pins");
    renderTable();
    refreshPreview();
  }

  function startOrConfirmBatch(action) {
    const packages = Array.from(state.checkedIds);
    refreshPreview(action);
    if (["install", "force-install", "uninstall", "force-uninstall", "pin-blocking", "pin-remove"].includes(action) && packages.length === 0) {
      appendLog(`Notice: Check at least one package in the checklist before "${action}".`);
      return;
    }
    if (action.includes("uninstall")) {
      state.pendingAction = { action, packages };
      els.confirmMsg.textContent = `Confirm "${action}" on ${packages.length} checked package(s)?`;
      els.confirmBar.classList.remove("hidden");
      return;
    }
    dispatchExecution(action, packages);
  }

  async function dispatchExecution(action, packages) {
    els.confirmBar.classList.add("hidden");
    const res = await fetch("/api/execute", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ action, packages, options: collectDeeperOptions() }),
    });
    const data = await res.json();
    if (!res.ok) {
      appendLog(`Error: ${data.error}`);
      return;
    }
    state.activeJobId = data.job_id;
    state.logOffset = 0;
    els.btnStopJob.disabled = false;
    setJobUi("running", 0, data.total);
    startJobStream(data.job_id);
  }

  function setJobUi(status, completed, total) {
    els.jobStatus.textContent = status;
    els.jobStatus.className = `status-pill status-${status}`;
    const pct = total > 0 ? Math.round((completed / total) * 100) : 0;
    els.progressFill.style.width = `${pct}%`;
    els.progressText.textContent = `${completed} / ${total}`;
  }

  function finishJobUi(status) {
    els.btnStopJob.disabled = true;
    if (state.view === "upgrades") loadUpgrades();
    if (state.view === "installed") loadInstalled();
    if (state.view === "pins") loadPins();
    appendLog(`[Job ${status}]`);
  }

  function startJobStream(jobId) {
    if (state.eventSource) state.eventSource.close();
    if (state.pollTimer) { clearInterval(state.pollTimer); state.pollTimer = null; }
    if (typeof EventSource === "undefined") { startPolling(); return; }
    const es = new EventSource(`/api/job/${jobId}/stream`);
    state.eventSource = es;
    es.onmessage = (ev) => {
      const payload = JSON.parse(ev.data);
      if (payload.line) appendLog(payload.line);
      setJobUi(payload.status, payload.completed, payload.total);
    };
    es.addEventListener("done", (ev) => {
      const payload = JSON.parse(ev.data);
      setJobUi(payload.status, payload.completed, payload.total);
      es.close();
      state.eventSource = null;
      finishJobUi(payload.status);
    });
    es.onerror = () => {
      es.close();
      state.eventSource = null;
      startPolling();
    };
  }

  function startPolling() {
    if (state.pollTimer) clearInterval(state.pollTimer);
    state.pollTimer = setInterval(async () => {
      if (!state.activeJobId) return;
      const res = await fetch(`/api/job/${state.activeJobId}?offset=${state.logOffset}`);
      if (!res.ok) return;
      const job = await res.json();
      state.logOffset = job.next_offset;
      (job.lines || []).forEach(appendLog);
      setJobUi(job.status, job.completed, job.total);
      if (job.status !== "running") {
        clearInterval(state.pollTimer);
        state.pollTimer = null;
        finishJobUi(job.status);
      }
    }, 500);
  }

  // Event Wiring
  document.getElementById("searchForm").addEventListener("submit", (e) => {
    e.preventDefault();
    runSearch();
  });

  document.getElementById("tileSearchFocus").addEventListener("click", () => {
    if (els.searchInput.value.trim()) runSearch();
    else els.searchInput.focus();
  });

  document.getElementById("tileLoadInstalled").addEventListener("click", () => {
    switchView("installed");
    loadInstalled(els.searchInput.value.trim());
  });

  document.querySelectorAll("[data-action]").forEach((btn) => {
    btn.addEventListener("click", () => startOrConfirmBatch(btn.dataset.action));
  });

  document.getElementById("btnConfirmRun").addEventListener("click", () => {
    if (state.pendingAction) {
      const { action, packages } = state.pendingAction;
      state.pendingAction = null;
      dispatchExecution(action, packages);
    }
  });

  document.getElementById("btnConfirmCancel").addEventListener("click", () => {
    state.pendingAction = null;
    els.confirmBar.classList.add("hidden");
  });

  document.getElementById("btnAddDirectId").addEventListener("click", () => {
    const val = els.searchInput.value.trim();
    if (!val) return;
    const row = { name: val, id: val, version: "Direct ID", available: "-", match: "Manual", source: "winget" };
    if (!state.rowsByView[state.view].some((r) => r.id === val)) {
      state.rowsByView[state.view].unshift(row);
    }
    state.checkedIds.add(val);
    renderTable();
    refreshPreview();
  });

  document.getElementById("tabUpgrades").addEventListener("click", () => switchView("upgrades"));
  document.getElementById("tabSearch").addEventListener("click", () => switchView("search"));
  document.getElementById("tabInstalled").addEventListener("click", () => {
    switchView("installed");
    if (!state.rowsByView.installed.length) loadInstalled();
  });
  document.getElementById("tabPins").addEventListener("click", () => {
    switchView("pins");
    loadPins();
  });

  document.getElementById("btnRefreshView").addEventListener("click", () => {
    if (state.view === "upgrades") loadUpgrades();
    else if (state.view === "installed") loadInstalled(els.searchInput.value.trim());
    else if (state.view === "pins") loadPins();
    else runSearch();
  });

  document.getElementById("btnPinSelected").addEventListener("click", () => startOrConfirmBatch("pin-blocking"));
  document.getElementById("btnUnpinSelected").addEventListener("click", () => startOrConfirmBatch("pin-remove"));
  document.getElementById("btnSourceRepair").addEventListener("click", () => dispatchExecution("source-repair", []));
  document.getElementById("btnExportBundle").addEventListener("click", async () => {
    const packages = Array.from(state.checkedIds);
    if (!packages.length) {
      appendLog("Notice: Check 1+ packages before exporting a WinGet JSON bundle.");
      return;
    }
    const res = await fetch("/api/export-bundle", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ packages }),
    });
    const data = await res.json();
    if (!res.ok) {
      appendLog(`Export error: ${data.error}`);
      return;
    }
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "winget-pro-bundle.json";
    a.click();
    URL.revokeObjectURL(url);
    appendLog(`Exported WinGet bundle JSON with ${packages.length} package(s).`);
  });

  document.getElementById("btnToggleDeep").addEventListener("click", (e) => {
    const collapsed = els.deepPanel.classList.toggle("collapsed");
    e.currentTarget.setAttribute("aria-expanded", String(!collapsed));
    saveUiPrefs();
  });

  document.getElementById("presetSafe").addEventListener("click", () => { applyPreset("safe"); saveUiPrefs(); });
  document.getElementById("presetForce").addEventListener("click", () => { applyPreset("force"); saveUiPrefs(); });
  document.getElementById("presetPurge").addEventListener("click", () => { applyPreset("purge"); saveUiPrefs(); });

  els.deepPanel.querySelectorAll("input, select").forEach((el) => {
    el.addEventListener("change", () => { saveUiPrefs(); refreshPreview(); });
    el.addEventListener("input", () => { saveUiPrefs(); refreshPreview(); });
  });

  els.tableFilter.addEventListener("input", renderTable);

  els.pkgBody.addEventListener("change", (e) => {
    if (!e.target.classList.contains("row-chk")) return;
    const id = e.target.dataset.id;
    if (e.target.checked) state.checkedIds.add(id);
    else state.checkedIds.delete(id);
    renderTable();
    refreshPreview();
  });

  function formatMetadataCard(rawText) {
    const interesting = ["Publisher", "Version", "Homepage", "License", "Installer Url", "Installer SHA256"];
    const kv = [];
    for (const line of (rawText || "").split(/\r?\n/)) {
      const idx = line.indexOf(":");
      if (idx <= 0) continue;
      const k = line.slice(0, idx).trim();
      const v = line.slice(idx + 1).trim();
      if (interesting.includes(k) && v) {
        const valHtml = /^https?:\/\//i.test(v)
          ? `<a href="${escapeHtml(v)}" target="_blank" rel="noopener noreferrer">${escapeHtml(v)}</a>`
          : escapeHtml(v);
        kv.push(`<div class="meta-kv"><div class="mk">${escapeHtml(k)}</div><div class="mv">${valHtml}</div></div>`);
      }
    }
    return kv.length ? `<div class="meta-kv-grid">${kv.join("")}</div>` : "";
  }

  function closeModal() {
    document.getElementById("infoModal").classList.add("hidden");
    if (state.lastModalTrigger) {
      state.lastModalTrigger.focus();
      state.lastModalTrigger = null;
    }
  }

  els.pkgBody.addEventListener("click", async (e) => {
    if (!e.target.classList.contains("info-btn")) return;
    const id = e.target.dataset.id;
    state.lastModalTrigger = e.target;
    document.getElementById("modalTitle").textContent = `Package Details: ${id}`;
    const bodyEl = document.getElementById("modalBody");
    bodyEl.textContent = "Loading metadata...";
    document.getElementById("infoModal").classList.remove("hidden");
    document.getElementById("btnCloseModal").focus();
    try {
      const data = await fetchJson(`/api/show?id=${encodeURIComponent(id)}`);
      const raw = data.output || "No metadata.";
      const cards = formatMetadataCard(raw);
      bodyEl.innerHTML = `${cards}<pre style="margin:0;white-space:pre-wrap;font:inherit">${escapeHtml(raw)}</pre>`;
    } catch (err) {
      bodyEl.textContent = `Failed to load details: ${err.message}`;
    }
  });

  document.getElementById("btnCloseModal").addEventListener("click", closeModal);
  document.getElementById("infoModal").addEventListener("click", (e) => {
    if (e.target.id === "infoModal") closeModal();
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closeModal();
      els.confirmBar.classList.add("hidden");
    } else if ((e.ctrlKey && e.key.toLowerCase() === "k") || (e.key === "/" && document.activeElement.tagName !== "INPUT")) {
      e.preventDefault();
      els.searchInput.focus();
    }
  });

  els.masterCheck.addEventListener("change", () => {
    visibleRows().forEach((r) => (els.masterCheck.checked ? state.checkedIds.add(r.id) : state.checkedIds.delete(r.id)));
    renderTable();
    refreshPreview();
  });

  document.getElementById("btnSelectAll").addEventListener("click", () => {
    visibleRows().forEach((r) => state.checkedIds.add(r.id));
    renderTable();
    refreshPreview();
  });

  document.getElementById("btnSelectNone").addEventListener("click", () => {
    visibleRows().forEach((r) => state.checkedIds.delete(r.id));
    renderTable();
    refreshPreview();
  });

  document.getElementById("btnInvertSel").addEventListener("click", () => {
    visibleRows().forEach((r) => (state.checkedIds.has(r.id) ? state.checkedIds.delete(r.id) : state.checkedIds.add(r.id)));
    renderTable();
    refreshPreview();
  });

  document.getElementById("btnDoctor").addEventListener("click", async () => {
    const res = await fetch("/api/doctor");
    const data = await res.json();
    appendLog(`--- WinGet Doctor (${data.wgpro_path}) ---\n${data.output}`);
  });

  els.btnStopJob.addEventListener("click", async () => {
    if (!state.activeJobId) return;
    await fetch(`/api/job/${state.activeJobId}/stop`, { method: "POST" });
    appendLog("[Stopped by user]");
  });

  document.getElementById("btnCopyLog").addEventListener("click", (e) => {
    const btn = e.currentTarget;
    navigator.clipboard.writeText(els.consoleLog.textContent);
    btn.textContent = "Copied!";
    setTimeout(() => { btn.textContent = "Copy"; }, 1200);
  });

  document.getElementById("btnClearLog").addEventListener("click", () => {
    els.consoleLog.textContent = "Console cleared.";
  });

  restoreUiPrefs();
  loadUpgrades();
  refreshPreview();
})();
