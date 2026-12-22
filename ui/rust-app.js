/**
 * MYCALC 580X EDU — Rust Native UI Controller
 * 100% of math evaluation, symbolic formatting, solvers, TVM, GEOM, Stats,
 * Matrix, Vector, Base-N, Table & Formulas are computed by the compiled Rust backend.
 */
(function (global) {
  'use strict';

  const T = global.MyCalcTree;
  const X = global.MyCalcExtras;

  const MODES = [
    { id: '1', key: '1', name: 'Tính thường', short: '1: Tính thường' },
    { id: '2', key: '2', name: 'Số phức', short: '2: Số phức' },
    { id: '3', key: '3', name: 'Hệ cơ số', short: '3: Hệ cơ số' },
    { id: '4', key: '4', name: 'Ma trận', short: '4: Ma trận' },
    { id: '5', key: '5', name: 'Vectơ Oxyz', short: '5: Vectơ Oxyz' },
    { id: '6', key: '6', name: 'Thống kê', short: '6: Thống kê' },
    { id: '7', key: '7', name: 'Bảng giá trị', short: '7: Bảng giá trị' },
    { id: '8', key: '8', name: 'PT / Hệ PT', short: '8: PT / Hệ PT' },
    { id: '9', key: '9', name: 'Bất PT', short: '9: Bất PT' },
    { id: 'A', key: '0', name: 'Công thức', short: 'A: Công thức' },
    { id: 'B', key: 'DMS', name: 'TVM Tài chính', short: 'B: TVM' },
    { id: 'C', key: 'INV', name: 'GEOM Hình học', short: 'C: GEOM' }
  ];

  const MODE_ICONS = {
    '1': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M7 4l7 7M14 4l-7 7M22 7.5h9M10.5 16v8M6.5 20h8M22 20h9"/><circle cx="26.5" cy="4" r="1.4" fill="currentColor" stroke="none"/><circle cx="26.5" cy="11" r="1.4" fill="currentColor" stroke="none"/></svg>`,
    '2': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="30" height="20" rx="1.5"/><line x1="17" y1="4" x2="17" y2="24"/><text x="10" y="19" text-anchor="middle" font-family="Georgia,serif" font-style="italic" font-weight="700" font-size="14" fill="currentColor" stroke="none">i</text><path d="M29 9l-8 10h9" stroke-linecap="round" stroke-linejoin="round"/></svg>`,
    '3': `<svg class="mt-svg" viewBox="0 0 36 28"><text x="10" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11" fill="currentColor">2</text><text x="25" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11" fill="currentColor">8</text><text x="10" y="24" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="10.5" fill="currentColor">10</text><text x="25" y="24" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="10.5" fill="currentColor">16</text></svg>`,
    '4': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M9 4H5v20h4M27 4h4v20h-4"/><rect x="11" y="7" width="5" height="5"/><rect x="20" y="7" width="5" height="5"/><rect x="11" y="16" width="5" height="5"/><rect x="20" y="16" width="5" height="5"/></svg>`,
    '5': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 22V6M6.5 9.5L10 6l3.5 3.5"/><path d="M10 22h17M23.5 18.5L27 22l-3.5 3.5"/><path d="M10 22L24 8M19 8h5v5"/></svg>`,
    '6': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 4v19h27" stroke-linecap="round"/><rect x="9" y="16" width="4" height="7"/><rect x="14" y="12" width="4" height="11"/><rect x="19" y="8" width="4" height="15"/><rect x="24" y="14" width="4" height="9"/></svg>`,
    '7': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="28" height="20" rx="1.5"/><line x1="4" y1="10" x2="32" y2="10"/><line x1="18" y1="4" x2="18" y2="24"/><line x1="8" y1="15" x2="14" y2="15"/><line x1="22" y1="15" x2="28" y2="15"/><line x1="8" y1="20" x2="14" y2="20"/><line x1="22" y1="20" x2="28" y2="20"/></svg>`,
    '8': `<svg class="mt-svg" viewBox="0 0 36 28"><text x="11" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11.5" fill="currentColor">x</text><text x="24" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11.5" fill="currentColor">y</text><text x="18" y="24" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="12" fill="currentColor">= 0</text></svg>`,
    '9': `<svg class="mt-svg" viewBox="0 0 36 28"><text x="11" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11.5" fill="currentColor">x</text><text x="24" y="12" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="11.5" fill="currentColor">y</text><text x="18" y="24" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="12" fill="currentColor">&gt; 0</text></svg>`,
    'A': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M18 7c-3-2-8-2-12-1v16c4-1 9-1 12 1 3-2 8-2 12-1V6c-4-1-9-1-12 1z"/><line x1="18" y1="7" x2="18" y2="23"/><line x1="9" y1="11" x2="14" y2="11"/><line x1="9" y1="15" x2="14" y2="15"/><line x1="22" y1="11" x2="27" y2="11"/><line x1="22" y1="15" x2="27" y2="15"/></svg>`,
    'B': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 21l7-7 5 4 11-11"/><path d="M23 7h6v6"/><text x="13" y="26" text-anchor="middle" font-family="Segoe UI,sans-serif" font-weight="900" font-size="8.5" fill="currentColor" stroke="none">TVM %</text></svg>`,
    'C': `<svg class="mt-svg" viewBox="0 0 36 28" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"><polygon points="6,23 30,23 14,5"/><path d="M12,23a6,6 0 0 0 -1.5,-4.2"/><rect x="23" y="18" width="5" height="5" stroke-width="1.5"/></svg>`
  };

  const SHELL_THEMES = [
    { id: 'charcoal', bg: '#3f4146', name: 'Đen xám' },
    { id: 'cream', bg: '#f5efe0', name: 'Trắng kem' },
    { id: 'pink', bg: '#f8d7e5', name: 'Hồng nhạt' },
    { id: 'sky', bg: '#cfe6fc', name: 'Xanh nhạt' },
    { id: 'cement', bg: '#a7aeb5', name: 'Xám xi măng' }
  ];

  const DEFAULT_SETTINGS = {
    model: '580x',
    theme: 'charcoal',
    angleUnit: 'DEG',
    lcdCaptureStyle: 'lcd',
    highContrastKey: false,
    sound: true,
    touchLcd: true,
    zoom: 1,
    showKeylog: false
  };

  function loadSettings() {
    try {
      const raw = localStorage.getItem('mycalc_rust_settings_v1');
      return raw ? Object.assign({}, DEFAULT_SETTINGS, JSON.parse(raw)) : Object.assign({}, DEFAULT_SETTINGS);
    } catch {
      return Object.assign({}, DEFAULT_SETTINGS);
    }
  }
  function saveSettings() {
    try { localStorage.setItem('mycalc_rust_settings_v1', JSON.stringify(state.settings)); } catch {}
  }

  const state = {
    settings: loadSettings(),
    mode: '1',
    menuOpen: false,
    menuHighlightId: '1',
    shift: false,
    alpha: false,
    stoPending: false,
    editor: T.createEditor(),
    evaluated: false,
    lastResult: null,
    displayFormat: 'exact',
    hasMem: false,
    lastClearedRoot: null,
    history: [],
    historyIndex: -1,
    keylog: [],
    lastHighlightedBtn: null,
    formulasCache: null,
    // Solver states
    eqnTab: 'quad',
    ineqDeg: 2,
    ineqOp: '>',
    matSize: 2,
    vecDim: 3,
    baseVal: '255',
    baseCur: 10,
    activeSolverInput: null,
    solverInputFresh: true,
    // Mode 6 Stats spreadsheet
    statRows: [{ x: '', f: '1' }],
    statShowFreq: false,
    statView: 'table',
    statCursor: { row: 0, col: 'x' },
    statEditing: false,
    statBuffer: '',
    statLastRows: null,
    // Mode B TVM & Mode C GEOM
    tvmTab: 'simple',
    tvmCompMode: '0',
    tvmPerMode: 'loan',
    geomTab: 'dist',
    geomDistSub: 'pt_plane',
    geomAngleSub: 'lines',
    geomInterSub: 'lines2',
    geomRelSub: 'lines3'
  };

  const $ = (id) => document.getElementById(id);
  const elShell = $('calc-shell');
  const elModelTitle = $('model-title');
  const elFlagShift = $('flag-shift');
  const elFlagAlpha = $('flag-alpha');
  const elFlagSto = $('flag-sto');
  const elFlagMem = $('flag-mem');
  const elFlagAngle = $('flag-angle');
  const elModeName = $('lcd-mode-name');
  const elLcdMain = $('lcd-main');
  const elLcdPanel = $('lcd-panel');
  const elLcdExpr = $('lcd-expr');
  const elLcdResult = $('lcd-result');
  const elKeylogDock = $('keylog-dock');
  const elKeylogBody = $('keylog-body');
  const elKeylogCount = $('keylog-count');
  const elToast = $('toast');
  const elModalBackdrop = $('modal-backdrop');
  const elModalTitle = $('modal-title');
  const elModalBody = $('modal-body');
  const elRustPerf = $('offline-status');

  function escHTML(s) {
    return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  let toastTimer = null;
  function showToast(msg) {
    elToast.textContent = msg;
    elToast.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => elToast.classList.remove('show'), 2200);
  }

  function updateRustPerf(us) {
    if (elRustPerf && typeof us === 'number') {
      elRustPerf.textContent = `Rust Native · ${us} µs`;
    }
  }

  // ---------- Native Rust API Client ----------
  async function apiPost(path, params) {
    const body = new URLSearchParams();
    for (const [k, v] of Object.entries(params || {})) {
      if (v !== undefined && v !== null) body.set(k, String(v));
    }
    const resp = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded;charset=UTF-8' },
      body: body.toString()
    });
    const data = await resp.json();
    if (typeof data.us === 'number') updateRustPerf(data.us);
    return data;
  }

  // ---------- Natural AST -> Rust Expression Serializer ----------
  function seqToRustExpr(seq) {
    let out = '';
    for (const item of seq.items) {
      if (item.type === 'char') {
        if (item.value === '×10') out += '*10^';
        else out += item.value;
      } else if (item.type === 'op') {
        if (item.value === '÷R') out += ' divr ';
        else if (item.value === 'nPr') out += ' nPr ';
        else if (item.value === 'nCr') out += ' nCr ';
        else out += item.value;
      } else if (item.type === 'postfix') {
        out += item.value;
      } else if (item.type === 'const') {
        out += item.value === 'π' ? 'pi' : item.value;
      } else if (item.type === 'var') {
        out += item.value;
      } else if (item.type === 'func') {
        const fnMap = { 'sin⁻¹': 'asin', 'cos⁻¹': 'acos', 'tan⁻¹': 'atan' };
        out += (fnMap[item.value] || item.value) + '(';
      } else if (item.type === 'frac') {
        out += `((${seqToRustExpr(item.num)})/(${seqToRustExpr(item.den)}))`;
      } else if (item.type === 'sqrt') {
        out += `sqrt(${seqToRustExpr(item.body)})`;
      } else if (item.type === 'nroot') {
        out += `nroot(${seqToRustExpr(item.index)},${seqToRustExpr(item.body)})`;
      } else if (item.type === 'sup') {
        out += `^(${seqToRustExpr(item.exp)})`;
      } else if (item.type === 'logbase') {
        out += `logb(${seqToRustExpr(item.base)},${seqToRustExpr(item.arg)})`;
      } else if (item.type === 'abs') {
        out += `abs(${seqToRustExpr(item.body)})`;
      } else if (item.type === 'deriv') {
        out += `deriv(${seqToRustExpr(item.expr)},${seqToRustExpr(item.at)})`;
      } else if (item.type === 'integ') {
        out += `integ(${seqToRustExpr(item.expr)},${seqToRustExpr(item.low)},${seqToRustExpr(item.high)})`;
      } else if (item.type === 'sum') {
        out += `sum(${seqToRustExpr(item.expr)},${seqToRustExpr(item.low)},${seqToRustExpr(item.high)})`;
      }
    }
    return out;
  }

  function balanceParens(expr) {
    let open = 0;
    for (const ch of expr) {
      if (ch === '(') open++;
      else if (ch === ')' && open > 0) open--;
    }
    return open > 0 ? expr + ')'.repeat(open) : expr;
  }

  // ---------- Textbook HTML Formatter for Rust Result Strings ----------
  function renderRadicalHTML(token) {
    const m = token.match(/^([−-]?)(\d*)√(\d+)$/);
    if (!m) return escHTML(token);
    const [, sign, coeff, inside] = m;
    return `${sign}${coeff}<span class="r-sqrt"><span class="m-rad-wrap"><svg class="m-rad-svg" viewBox="0 0 18 40" preserveAspectRatio="none" aria-hidden="true"><path d="M 1 25 L 4.8 22.5 L 9.2 38.5 L 17 0.4 L 18.5 0.4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="miter" stroke-linecap="butt" vector-effect="non-scaling-stroke"/></svg></span><span class="r-rad-body">${inside}</span></span>`;
  }

  function formatRustTextToHTML(txt) {
    if (!txt) return '';
    const s = String(txt).trim();
    // Scientific notation a×10^b
    const sci = s.match(/^([−-]?\d+(?:\.\d+)?)×10\^([−-]?\d+)$/);
    if (sci) {
      return `${escHTML(sci[1])}<span class="r-sci">×10<sup>${escHTML(sci[2])}</sup></span>`;
    }
    // Single exact fraction like −7/2, √2/2, 3π/4, 2√3/5
    if (s.includes('/') && !s.includes(' ') && s.split('/').length === 2) {
      const [rawNum, den] = s.split('/');
      const neg = rawNum.startsWith('−') || rawNum.startsWith('-');
      const numBody = neg ? rawNum.slice(1) : rawNum;
      const numHTML = numBody.includes('√') ? renderRadicalHTML(numBody) : escHTML(numBody);
      return `${neg ? '−' : ''}<span class="r-frac"><span class="r-num">${numHTML}</span><span class="r-den">${escHTML(den)}</span></span>`;
    }
    // Standalone radical like 2√3 or −√2
    if (/^[−-]?\d*√\d+$/.test(s)) {
      return renderRadicalHTML(s);
    }
    // Mixed fraction like "2 3/5"
    const mix = s.match(/^([−-]?\d+)\s+(\d+)\/(\d+)$/);
    if (mix) {
      return `${escHTML(mix[1])}<span class="r-frac"><span class="r-num">${mix[2]}</span><span class="r-den">${mix[3]}</span></span>`;
    }
    return escHTML(s);
  }

  // ---------- Viewport Auto-Fit & Settings ----------
  function fitCalculatorToViewport() {
    if (!elShell) return;
    const natW = Math.max(elShell.offsetWidth, elShell.scrollWidth) || 392;
    const natH = Math.max(elShell.offsetHeight, elShell.scrollHeight) || 804;
    const keylogH = elKeylogDock && !elKeylogDock.classList.contains('hidden') ? elKeylogDock.offsetHeight + 8 : 0;
    const vw = Math.min(window.innerWidth, document.documentElement.clientWidth || window.innerWidth);
    const vh = Math.min(window.innerHeight, document.documentElement.clientHeight || window.innerHeight);
    const availW = Math.max(200, vw - 12);
    const availH = Math.max(240, vh - keylogH - 12);
    const fitScale = Math.min(availW / natW, availH / natH);
    const desired = Math.min(state.settings.zoom, fitScale);
    const finalScale = Math.max(0.4, Math.min(desired, 1.35));
    document.documentElement.style.setProperty('--calc-scale', finalScale.toFixed(4));
  }

  function applySettingsToDOM() {
    const s = state.settings;
    elShell.dataset.theme = s.theme;
    elShell.dataset.model = s.model;
    elModelTitle.textContent = s.model === '580x' ? '580X EDU' : '570S EDU';
    elFlagAngle.textContent = s.angleUnit === 'DEG' ? 'D' : s.angleUnit === 'RAD' ? 'R' : 'G';
    elKeylogDock.classList.toggle('hidden', !s.showKeylog);
    $('zoom-indicator').textContent = s.zoom === 1
      ? 'Freeware · MYCALC EDU · Rust v1.3.1'
      : `Freeware · MYCALC EDU · Rust ${Math.round(s.zoom * 100)}%`;
    requestAnimationFrame(fitCalculatorToViewport);
  }

  function renderStatusFlags() {
    elFlagShift.classList.toggle('hidden', !state.shift);
    elFlagAlpha.classList.toggle('hidden', !state.alpha);
    elFlagSto.classList.toggle('hidden', !state.stoPending);
    elFlagMem.classList.toggle('hidden', !state.hasMem);
    elFlagAngle.textContent = state.settings.angleUnit === 'DEG' ? 'D' : state.settings.angleUnit === 'RAD' ? 'R' : 'G';
    const shiftBtn = document.querySelector('[data-key="SHIFT"]');
    const alphaBtn = document.querySelector('[data-key="ALPHA"]');
    if (shiftBtn) shiftBtn.classList.toggle('is-toggled-shift', state.shift);
    if (alphaBtn) alphaBtn.classList.toggle('is-toggled-alpha', state.alpha);
    const modeObj = MODES.find((m) => m.id === state.mode) || MODES[0];
    elModeName.textContent = state.menuOpen ? 'CHỌN CHẾ ĐỘ' : modeObj.short;
  }

  function renderLCD() {
    renderStatusFlags();
    if (state.menuOpen) {
      elLcdMain.classList.add('hidden');
      elLcdPanel.classList.remove('hidden');
      renderModeMenu();
      return;
    }
    if (state.mode === '1' || state.mode === '2') {
      elLcdPanel.classList.add('hidden');
      elLcdMain.classList.remove('hidden');
      elLcdExpr.innerHTML = T.renderToHTML(state.editor.root, state.editor.cursor, !state.evaluated);
      renderResultLine();
      const cur = elLcdExpr.querySelector('.m-cursor');
      if (cur && cur.scrollIntoView) cur.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    } else {
      elLcdMain.classList.add('hidden');
      elLcdPanel.classList.remove('hidden');
      renderActiveSolverPanel();
    }
  }

  function renderResultLine() {
    const r = state.lastResult;
    elLcdResult.classList.remove('is-error');
    if (!r) { elLcdResult.innerHTML = ''; return; }
    if (!r.ok && r.error) {
      elLcdResult.classList.add('is-error');
      elLcdResult.textContent = r.error;
      return;
    }
    if (r.kind === 'info') {
      elLcdResult.innerHTML = `<span style="font-size:15px;">${r.html}</span>`;
      return;
    }
    if (r.kind === 'divr' || r.kind === 'solve') {
      const txt = state.displayFormat === 'decimal' ? r.decimal : r.exact;
      elLcdResult.innerHTML = `<span style="font-size:19px;">${escHTML(txt)}</span>`;
      return;
    }
    if (r.kind === 'complex') {
      if (state.displayFormat === 'polar' && r.polar) {
        elLcdResult.innerHTML = `<span class="lcd-hint-tag">r∠θ</span>${escHTML(r.polar)}`;
      } else if (state.displayFormat === 'decimal') {
        elLcdResult.innerHTML = escHTML(r.decimal);
      } else {
        elLcdResult.innerHTML = escHTML(r.exact);
      }
      return;
    }
    if (r.kind === 'real') {
      const fmt = state.displayFormat;
      if (fmt === 'fact' && r.fact) {
        elLcdResult.innerHTML = `<span class="lcd-hint-tag">FACT</span>${escHTML(r.fact)}`;
        return;
      }
      if (fmt === 'dms' && r.dms) {
        elLcdResult.innerHTML = `<span class="lcd-hint-tag">DMS</span>${escHTML(r.dms)}`;
        return;
      }
      if (fmt === 'mixed' && r.mixed) {
        elLcdResult.innerHTML = `<span class="lcd-hint-tag">a b/c</span>${formatRustTextToHTML(r.mixed)}`;
        return;
      }
      if (fmt === 'eng' && typeof r.value === 'number') {
        const val = r.value;
        if (val === 0) { elLcdResult.innerHTML = '0'; return; }
        const exp3 = Math.floor(Math.log10(Math.abs(val)) / 3) * 3;
        const mant = (val / Math.pow(10, exp3)).toPrecision(7).replace(/\.?0+$/, '');
        const expStr = String(exp3).replace('-', '−');
        elLcdResult.innerHTML = `<span class="lcd-hint-tag">ENG</span>${mant.replace('-', '−')}<span class="r-sci">×10<sup>${expStr}</sup></span>`;
        return;
      }
      if (fmt === 'decimal') {
        elLcdResult.innerHTML = formatRustTextToHTML(r.decimal);
      } else {
        elLcdResult.innerHTML = formatRustTextToHTML(r.exact);
      }
    }
  }

  // ---------- Keylog & Feedback ----------
  function pushKeylog(cap) {
    if (!cap) return;
    state.keylog.push(cap);
    if (state.keylog.length > 120) state.keylog.shift();
    elKeylogCount.textContent = `${state.keylog.length} phím`;
    elKeylogBody.innerHTML = state.keylog.length === 0
      ? '<span class="keylog-empty">Các phím bạn bấm sẽ hiện tại đây…</span>'
      : state.keylog.map((c, idx) => `<span class="kcap${idx === state.keylog.length - 1 ? ' kcap-last' : ''}">${escHTML(c)}</span>`).join('');
    elKeylogBody.scrollTop = elKeylogBody.scrollHeight;
  }

  function feedbackButton(btnEl, isSpecial = false) {
    if (state.settings.sound && X) X.playKeyClick(isSpecial);
    if (!btnEl) return;
    btnEl.classList.add('is-pressed');
    setTimeout(() => btnEl.classList.remove('is-pressed'), 100);
    if (state.settings.highContrastKey) {
      if (state.lastHighlightedBtn) state.lastHighlightedBtn.classList.remove('hi-last');
      btnEl.classList.add('hi-last');
      state.lastHighlightedBtn = btnEl;
    }
  }

  // ---------- Mode Selection & Menu ----------
  function selectMode(modeId) {
    state.menuOpen = false;
    state.shift = false;
    state.alpha = false;
    state.stoPending = false;
    if (modeId === 'A') {
      openFormulasModal();
      renderLCD();
      return;
    }
    state.mode = modeId;
    if (modeId === '1' || modeId === '2') {
      state.evaluated = false;
      state.lastResult = null;
    }
    renderLCD();
  }

  function renderModeMenu() {
    const activeId = state.menuHighlightId || state.mode;
    const curModeObj = MODES.find((m) => m.id === activeId) || MODES[0];
    elLcdPanel.innerHTML = `
      <div class="menu-screen">
        <div class="menu-grid">
          ${MODES.map((m) => `
            <button class="menu-tile${activeId === m.id ? ' active' : ''}" data-mode-id="${m.id}" data-mode-label="${escHTML(m.id + ': ' + m.name)}" title="${escHTML(m.id + ': ' + m.name)}">
              ${MODE_ICONS[m.id] || ''}
              <span class="mt-badge">${m.id}</span>
            </button>
          `).join('')}
        </div>
        <div id="menu-caption" class="menu-caption">${escHTML(curModeObj.id + ': ' + curModeObj.name)}</div>
      </div>
    `;
    const capEl = $('menu-caption');
    elLcdPanel.querySelectorAll('.menu-tile').forEach((btn) => {
      btn.onmouseenter = () => {
        state.menuHighlightId = btn.dataset.modeId;
        if (capEl) capEl.textContent = btn.dataset.modeLabel;
      };
      btn.onclick = () => selectMode(btn.dataset.modeId);
    });
  }

  // ---------- Rust Evaluation (Mode 1 & Mode 2) ----------
  function prepareEditAfterEval(continueWithAns = false) {
    if (!state.evaluated) return;
    state.evaluated = false;
    const prevWasError = state.lastResult && !state.lastResult.ok && state.lastResult.error;
    T.clear(state.editor);
    state.lastResult = null;
    state.displayFormat = 'exact';
    if (continueWithAns && !prevWasError) T.insertChar(state.editor, 'Ans', 'var');
  }

  async function evaluateCurrentExpression(forceDecimal = false, solveX0 = null) {
    if (T.isEmpty(state.editor)) return;
    const expr = balanceParens(seqToRustExpr(state.editor.root));
    if (expr.includes('=') && solveX0 === null) {
      openSolveModal();
      return;
    }
    try {
      const params = {
        expr,
        angle: state.settings.angleUnit,
        complex: state.mode === '2' ? '1' : '0'
      };
      if (solveX0 !== null) params.x0 = solveX0;
      const res = await apiPost('/api/eval', params);
      state.lastResult = res;
      state.evaluated = true;
      state.displayFormat = forceDecimal ? 'decimal' : 'exact';
      if (res.ok) {
        state.history.push({ rootClone: T.cloneSeq(state.editor.root), res });
        if (state.history.length > 40) state.history.shift();
        state.historyIndex = state.history.length;
      }
    } catch {
      state.lastResult = { ok: false, error: 'Rust Engine ERROR' };
      state.evaluated = true;
    }
    renderLCD();
  }

  function recallHistory(dir) {
    if (state.history.length === 0) return;
    if (state.historyIndex < 0) state.historyIndex = state.history.length;
    const next = state.historyIndex + dir;
    if (next < 0 || next >= state.history.length) return;
    state.historyIndex = next;
    const h = state.history[next];
    state.editor.root = T.cloneSeq(h.rootClone);
    state.editor.cursor = { seq: state.editor.root, index: state.editor.root.items.length };
    state.lastResult = h.res;
    state.evaluated = true;
    state.displayFormat = 'exact';
    renderLCD();
  }

  // ---------- Main Key Dispatcher ----------
  async function handleKey(key, btnEl = null) {
    const cap = btnEl ? btnEl.dataset.cap : key;
    feedbackButton(btnEl, ['EQ', 'AC', 'DEL', 'MENU', 'SHIFT', 'ALPHA'].includes(key));

    if (state.menuOpen) {
      if (key === 'MENU' || key === 'AC' || key === 'ON') { state.menuOpen = false; renderLCD(); return; }
      if (['LEFT', 'RIGHT', 'UP', 'DOWN'].includes(key)) {
        const curIdx = Math.max(0, MODES.findIndex((m) => m.id === state.menuHighlightId));
        let nextIdx = curIdx;
        if (key === 'LEFT') nextIdx = (curIdx - 1 + MODES.length) % MODES.length;
        else if (key === 'RIGHT') nextIdx = (curIdx + 1) % MODES.length;
        else if (key === 'UP') nextIdx = (curIdx - 4 + MODES.length) % MODES.length;
        else if (key === 'DOWN') nextIdx = (curIdx + 4) % MODES.length;
        state.menuHighlightId = MODES[nextIdx].id;
        renderModeMenu();
        return;
      }
      if (key === 'EQ') { selectMode(state.menuHighlightId || state.mode); return; }
      const found = MODES.find((m) => m.key === key || m.id === key);
      if (found) { selectMode(found.id); return; }
      return;
    }

    if (key === 'MENU') {
      if (state.shift) { state.shift = false; openSettingsModal(); renderStatusFlags(); return; }
      state.menuOpen = true;
      state.menuHighlightId = state.mode;
      pushKeylog('MENU');
      renderLCD();
      return;
    }

    if (key === 'ON') {
      state.shift = false; state.alpha = false; state.stoPending = false; state.menuOpen = false;
      T.clear(state.editor);
      state.evaluated = false; state.lastResult = null; state.displayFormat = 'exact';
      if (state.mode !== '1' && state.mode !== '2') state.mode = '1';
      pushKeylog('ON');
      renderLCD();
      return;
    }

    if (state.mode !== '1' && state.mode !== '2') {
      handleSolverKey(key, cap);
      return;
    }

    if (key === 'SHIFT') { state.shift = !state.shift; state.alpha = false; pushKeylog('SHIFT'); renderStatusFlags(); return; }
    if (key === 'ALPHA') { state.alpha = !state.alpha; state.shift = false; pushKeylog('ALPHA'); renderStatusFlags(); return; }

    if (state.stoPending) {
      const varKeyMap = { NEG: 'A', DMS: 'B', INV: 'C', SIN: 'D', COS: 'E', TAN: 'F', LPAREN: 'X', RPAREN: 'Y', SD: 'Z', MPLUS: 'M', VAR_X: 'X' };
      const targetVar = varKeyMap[key];
      state.stoPending = false;
      if (targetVar) {
        const res = await apiPost('/api/var', { op: 'set', name: targetVar });
        if (targetVar === 'M') state.hasMem = true;
        state.evaluated = true;
        state.lastResult = { ok: true, kind: 'info', html: escHTML(res.text || `Ans → ${targetVar}`) };
        pushKeylog(`→${targetVar}`);
        showToast(`Đã lưu vào biến ${targetVar}`);
        renderLCD();
        return;
      }
    }

    const isShift = state.shift;
    const isAlpha = state.alpha;
    state.shift = false;
    state.alpha = false;

    if (key === 'LEFT') { if (state.evaluated) state.evaluated = false; T.moveLeft(state.editor); renderLCD(); return; }
    if (key === 'RIGHT') { if (state.evaluated) state.evaluated = false; T.moveRight(state.editor); renderLCD(); return; }
    if (key === 'UP') { if (state.evaluated || T.isEmpty(state.editor)) recallHistory(-1); else { T.moveUp(state.editor); renderLCD(); } return; }
    if (key === 'DOWN') { if (state.evaluated) recallHistory(1); else { T.moveDown(state.editor); renderLCD(); } return; }

    if (key === 'AC') {
      if (isShift) { showToast('MYCALC 580X Rust đã tạm nghỉ (Nhấn ON để bật)'); return; }
      if (!T.isEmpty(state.editor)) state.lastClearedRoot = T.cloneSeq(state.editor.root);
      T.clear(state.editor);
      state.evaluated = false; state.lastResult = null; state.displayFormat = 'exact';
      pushKeylog('AC');
      renderLCD();
      return;
    }

    if (key === 'DEL') {
      if (isAlpha && state.lastClearedRoot) {
        state.editor.root = T.cloneSeq(state.lastClearedRoot);
        state.editor.cursor = { seq: state.editor.root, index: state.editor.root.items.length };
        state.evaluated = false; state.lastResult = null;
        showToast('Đã hoàn tác biểu thức (UNDO)');
        renderLCD();
        return;
      }
      if (state.evaluated) state.evaluated = false;
      T.backspace(state.editor);
      pushKeylog('DEL');
      renderLCD();
      return;
    }

    if (key === 'EQ') { pushKeylog(isShift ? '≈' : '='); await evaluateCurrentExpression(isShift); return; }

    if (key === 'SD') {
      if (isAlpha) { prepareEditAfterEval(false); T.insertChar(state.editor, 'Z', 'var'); renderLCD(); return; }
      if (state.evaluated && state.lastResult && state.lastResult.ok) {
        if (isShift) state.displayFormat = state.displayFormat === 'mixed' ? 'exact' : 'mixed';
        else if (state.lastResult.kind === 'complex') state.displayFormat = state.displayFormat === 'polar' ? 'exact' : 'polar';
        else state.displayFormat = state.displayFormat === 'decimal' ? 'exact' : 'decimal';
        pushKeylog(isShift ? 'a b/c' : 'S⇔D');
        renderLCD();
        return;
      }
    }

    if (key === 'DMS') {
      if (isShift) {
        if (state.evaluated && state.lastResult && state.lastResult.fact) {
          state.displayFormat = state.displayFormat === 'fact' ? 'exact' : 'fact';
          pushKeylog('FACT');
          renderLCD();
          return;
        }
        showToast('Tính một số nguyên ≥ 2 rồi bấm SHIFT + °′″ (FACT)');
        return;
      }
      if (isAlpha) { prepareEditAfterEval(false); T.insertChar(state.editor, 'B', 'var'); renderLCD(); return; }
      if (state.evaluated && state.lastResult && state.lastResult.dms) {
        state.displayFormat = state.displayFormat === 'dms' ? 'exact' : 'dms';
        pushKeylog('°′″');
        renderLCD();
        return;
      }
      prepareEditAfterEval(false);
      T.insertChar(state.editor, '°', 'postfix');
      renderLCD();
      return;
    }

    if (key === 'ENG') {
      if (isShift) { prepareEditAfterEval(false); T.insertChar(state.editor, '∠', 'op'); renderLCD(); return; }
      if (isAlpha) { prepareEditAfterEval(false); T.insertChar(state.editor, 'i', 'const'); renderLCD(); return; }
      if (state.mode === '2' && !state.evaluated) { T.insertChar(state.editor, 'i', 'const'); renderLCD(); return; }
      if (state.evaluated && state.lastResult && state.lastResult.kind === 'real') {
        state.displayFormat = state.displayFormat === 'eng' ? 'exact' : 'eng';
        renderLCD();
        return;
      }
      return;
    }

    if (key === 'STO') {
      if (isShift) { await openRecallModal(); return; }
      state.stoPending = true;
      showToast('Chọn biến A–F, X, Y, Z hoặc M để lưu Ans');
      renderStatusFlags();
      return;
    }

    if (key === 'MPLUS') {
      if (isAlpha) { prepareEditAfterEval(false); T.insertChar(state.editor, 'M', 'var'); renderLCD(); return; }
      const opSign = isShift ? '-' : '+';
      const res = await apiPost('/api/eval', { expr: `M ${opSign} Ans`, angle: state.settings.angleUnit, complex: '0' });
      if (res.ok && typeof res.value === 'number') {
        await apiPost('/api/var', { op: 'set', name: 'M', val: res.value });
        state.hasMem = Math.abs(res.value) > 1e-12;
        showToast(`M ${opSign}= Ans (${res.exact})`);
      }
      renderLCD();
      return;
    }

    if (key === 'CALC') {
      if (isShift) { openSolveModal(); return; }
      if (isAlpha) { prepareEditAfterEval(false); T.insertChar(state.editor, '=', 'op'); renderLCD(); return; }
      await openCalcModal();
      return;
    }

    if (key === 'OPTN') { openOptnModal(); return; }
    if (key === '7' && isShift) { openConstantsModal(); return; }
    if (key === '8' && isShift) { openUnitConvModal(); return; }
    if (key === '9' && isShift) { await resetAllVars(); return; }

    // Input keys
    const continueAns = ['ADD', 'SUB', 'MUL', 'DIV', 'SQ', 'POW', 'INV'].includes(key);
    if (state.evaluated) prepareEditAfterEval(continueAns && !isShift && !isAlpha);

    if (/^[0-9]$/.test(key)) {
      if (key === '0' && isShift) {
        T.insertChar(state.editor, String(Math.round(Math.random() * 100) / 100));
      } else {
        T.insertChar(state.editor, key);
      }
      pushKeylog(key);
      renderLCD();
      return;
    }
    if (key === 'DOT') {
      if (isShift) {
        const r = Math.floor(Math.random() * 1000) / 1000;
        for (const ch of r.toFixed(3)) T.insertChar(state.editor, ch);
      } else if (isAlpha) {
        const r = Math.floor(Math.random() * 100) + 1;
        for (const ch of String(r)) T.insertChar(state.editor, ch);
      } else {
        T.insertChar(state.editor, '.');
      }
      pushKeylog('.');
      renderLCD();
      return;
    }

    switch (key) {
      case 'ADD':
        if (isShift) T.insertFunc(state.editor, 'pol', 'Pol(');
        else if (isAlpha) T.insertFunc(state.editor, 'int', 'Int(');
        else T.insertChar(state.editor, '+', 'op');
        break;
      case 'SUB':
        if (isShift) T.insertFunc(state.editor, 'rec', 'Rec(');
        else if (isAlpha) T.insertFunc(state.editor, 'intg', 'Intg(');
        else T.insertChar(state.editor, '-', 'op');
        break;
      case 'MUL':
        if (isShift) T.insertChar(state.editor, 'nPr', 'op');
        else if (isAlpha) T.insertFunc(state.editor, 'gcd', 'GCD(');
        else T.insertChar(state.editor, '*', 'op');
        break;
      case 'DIV':
        if (isShift) T.insertChar(state.editor, 'nCr', 'op');
        else if (isAlpha) T.insertFunc(state.editor, 'lcm', 'LCM(');
        else T.insertChar(state.editor, '/', 'op');
        break;
      case 'EXP10':
        if (isShift) T.insertChar(state.editor, 'π', 'const');
        else if (isAlpha) T.insertChar(state.editor, 'e', 'const');
        else { T.insertChar(state.editor, '×10', 'char'); T.insertSup(state.editor); }
        break;
      case 'ANS':
        if (isShift) T.insertChar(state.editor, '%', 'postfix');
        else if (isAlpha) T.insertChar(state.editor, 'PreAns', 'var');
        else T.insertChar(state.editor, 'Ans', 'var');
        break;
      case 'FRAC':
        if (isAlpha) T.insertChar(state.editor, '÷R', 'op');
        else T.insertFrac(state.editor);
        break;
      case 'SQRT':
        if (isShift) T.insertNRoot(state.editor, '3');
        else if (isAlpha) T.insertNRoot(state.editor);
        else T.insertSqrt(state.editor);
        break;
      case 'SQ':
        T.insertSup(state.editor, isShift ? '3' : '2');
        break;
      case 'POW':
        if (isShift) T.insertNRoot(state.editor);
        else T.insertSup(state.editor);
        break;
      case 'LOGBASE':
        if (isShift) { T.insertChar(state.editor, '1'); T.insertChar(state.editor, '0'); T.insertSup(state.editor); }
        else T.insertLogBase(state.editor);
        break;
      case 'LN':
        if (isShift) { T.insertChar(state.editor, 'e', 'const'); T.insertSup(state.editor); }
        else T.insertFunc(state.editor, 'ln', 'ln(');
        break;
      case 'NEG':
        if (isShift) T.insertFunc(state.editor, 'log', 'log(');
        else if (isAlpha) T.insertChar(state.editor, 'A', 'var');
        else T.insertChar(state.editor, '-', 'op');
        break;
      case 'INV':
        if (isShift) T.insertChar(state.editor, '!', 'postfix');
        else if (isAlpha) T.insertChar(state.editor, 'C', 'var');
        else T.insertSup(state.editor, '-1');
        break;
      case 'SIN':
        if (isShift) T.insertFunc(state.editor, 'asin', 'sin⁻¹(');
        else if (isAlpha) T.insertChar(state.editor, 'D', 'var');
        else T.insertFunc(state.editor, 'sin', 'sin(');
        break;
      case 'COS':
        if (isShift) T.insertFunc(state.editor, 'acos', 'cos⁻¹(');
        else if (isAlpha) T.insertChar(state.editor, 'E', 'var');
        else T.insertFunc(state.editor, 'cos', 'cos(');
        break;
      case 'TAN':
        if (isShift) T.insertFunc(state.editor, 'atan', 'tan⁻¹(');
        else if (isAlpha) T.insertChar(state.editor, 'F', 'var');
        else T.insertFunc(state.editor, 'tan', 'tan(');
        break;
      case 'LPAREN':
        if (isShift) T.insertAbs(state.editor);
        else if (isAlpha) T.insertChar(state.editor, 'X', 'var');
        else T.insertChar(state.editor, '(', 'char');
        break;
      case 'RPAREN':
        if (isShift) T.insertChar(state.editor, ',', 'char');
        else if (isAlpha) T.insertChar(state.editor, 'Y', 'var');
        else T.insertChar(state.editor, ')', 'char');
        break;
      case 'VAR_X':
        if (isShift) T.insertSum(state.editor);
        else T.insertChar(state.editor, 'X', 'var');
        break;
      case 'INTEG':
        if (isShift) T.insertDeriv(state.editor);
        else T.insertInteg(state.editor);
        break;
      default: break;
    }
    pushKeylog(cap);
    renderLCD();
  }

  // ---------- Solver Shared Keypad Routing ----------
  function getSolverInputs() {
    return Array.from(elLcdPanel.querySelectorAll('input.solver-input'));
  }

  function setActiveSolverInput(inp, fresh = true) {
    getSolverInputs().forEach((el) => el.classList.remove('active-cell'));
    state.activeSolverInput = inp || null;
    state.solverInputFresh = fresh;
    if (inp) {
      inp.classList.add('active-cell');
      if (inp.scrollIntoView) inp.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }
  }

  function bindSolverInputs() {
    const inputs = getSolverInputs();
    inputs.forEach((inp) => {
      inp.addEventListener('focus', () => setActiveSolverInput(inp, true));
      inp.addEventListener('click', () => setActiveSolverInput(inp, true));
      inp.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') { e.preventDefault(); triggerSolverAction(true); }
      });
    });
    if (inputs.length > 0) setActiveSolverInput(inputs[0], true);
  }

  function triggerSolverAction(advance = false) {
    const actionBtn = $('eq-solve') || $('iq-go') || $('vec-calc') || $('tb-run') || $('bn-go') || $('tvm-run') || $('geom-run') || $('m-add');
    if (actionBtn) actionBtn.click();
    if (advance) {
      const inputs = getSolverInputs();
      if (inputs.length > 1 && state.activeSolverInput) {
        const idx = inputs.indexOf(state.activeSolverInput);
        if (idx !== -1 && idx < inputs.length - 1) setActiveSolverInput(inputs[idx + 1], true);
      }
    }
  }

  function renderRowsHTML(rows) {
    return (rows || []).map((row) => {
      const k = Array.isArray(row) ? row[0] : (row.label ?? '');
      const v = Array.isArray(row) ? row[1] : (row.value ?? '');
      return `
      <div class="res-row">
        <span class="rk">${escHTML(k)}</span>
        <span class="rv">${formatRustTextToHTML(v)}</span>
      </div>
    `;
    }).join('');
  }

  function handleSolverKey(key, cap) {
    if (key === 'SHIFT') { state.shift = !state.shift; state.alpha = false; renderStatusFlags(); return; }
    if (key === 'ALPHA') { state.alpha = !state.alpha; state.shift = false; renderStatusFlags(); return; }
    const isShift = state.shift, isAlpha = state.alpha;
    state.shift = false; state.alpha = false;
    renderStatusFlags();
    pushKeylog(cap);

    if (state.mode === '6') { handleStatsKey(key); return; }
    if (state.mode === '3') {
      const bm = { SQ: 10, POW: 16, LOGBASE: 2, LN: 8 };
      if (bm[key]) { state.baseCur = bm[key]; renderActiveSolverPanel(); return; }
    }

    const inputs = getSolverInputs();
    if (inputs.length === 0) return;
    if (!state.activeSolverInput || !elLcdPanel.contains(state.activeSolverInput)) setActiveSolverInput(inputs[0], true);
    const inp = state.activeSolverInput;
    const isFormula = inp.id === 'tb-fx';
    const isBase = inp.id === 'bn-input';

    if (['LEFT', 'RIGHT', 'UP', 'DOWN'].includes(key)) {
      const idx = inputs.indexOf(inp);
      const next = (key === 'RIGHT' || key === 'DOWN') ? (idx + 1) % inputs.length : (idx - 1 + inputs.length) % inputs.length;
      setActiveSolverInput(inputs[next], true);
      return;
    }
    if (key === 'EQ') { triggerSolverAction(true); return; }
    if (key === 'AC') { inp.value = ''; state.solverInputFresh = false; return; }
    if (key === 'DEL') { inp.value = inp.value.slice(0, -1); state.solverInputFresh = false; return; }

    let ch = null;
    if (/^[0-9]$/.test(key)) ch = key;
    else if (key === 'DOT') ch = '.';
    else if (key === 'NEG' || key === 'SUB') {
      if (isAlpha && isBase) ch = 'A';
      else if (!isFormula && !isBase && (state.solverInputFresh || inp.value === '')) ch = '-';
      else if (!isFormula && !isBase) { inp.value = inp.value.startsWith('-') ? inp.value.slice(1) : '-' + inp.value; state.solverInputFresh = false; return; }
      else ch = '-';
    } else if (isBase && isAlpha) {
      const hexMap = { DMS: 'B', INV: 'C', SIN: 'D', COS: 'E', TAN: 'F' };
      if (hexMap[key]) ch = hexMap[key];
    } else if (isFormula) {
      const fm = { ADD: '+', MUL: '*', DIV: '/', LPAREN: '(', RPAREN: ')', VAR_X: 'x', SQ: '^2', POW: '^', SQRT: 'sqrt(', SIN: 'sin(', COS: 'cos(', TAN: 'tan(', LN: 'ln(' };
      if (fm[key]) ch = fm[key];
    } else if (key === 'DIV' || key === 'FRAC') ch = '/';

    if (ch !== null) {
      inp.value = state.solverInputFresh ? ch : inp.value + ch;
      state.solverInputFresh = false;
      inp.dispatchEvent(new Event('input', { bubbles: true }));
    }
  }

  function renderActiveSolverPanel() {
    state.activeSolverInput = null;
    state.solverInputFresh = true;
    switch (state.mode) {
      case '3': renderBaseNPanel(); break;
      case '4': renderMatrixPanel(); break;
      case '5': renderVectorPanel(); break;
      case '6': renderStatsPanel(); break;
      case '7': renderTablePanel(); break;
      case '8': renderEqnPanel(); break;
      case '9': renderIneqPanel(); break;
      case 'B': renderTvmPanel(); break;
      case 'C': renderGeomPanel(); break;
      default: selectMode('1'); return;
    }
    bindSolverInputs();
  }

  // ---------- Mode 3: Base-N (Rust /api/basen) ----------
  function renderBaseNPanel() {
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>3: Hệ cơ số (Rust)</span>
        <div class="solver-tabs">
          ${[10, 16, 8, 2].map((b) => `<button class="stab${state.baseCur === b ? ' active' : ''}" data-base="${b}">${b === 10 ? 'DEC' : b === 16 ? 'HEX' : b === 8 ? 'OCT' : 'BIN'}</button>`).join('')}
        </div>
      </div>
      <div class="solver-row">
        <label style="font-size:11px;font-weight:700;">Giá trị:</label>
        <input id="bn-input" class="solver-input" value="${escHTML(state.baseVal)}" />
        <button id="bn-go" class="solver-btn">Đổi</button>
      </div>
      <div id="bn-res" class="solver-result"></div>
    `;
    const run = async () => {
      state.baseVal = $('bn-input').value.trim() || '0';
      const data = await apiPost('/api/basen', { base: state.baseCur, val: state.baseVal });
      $('bn-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk" style="color:#991b1b;">${escHTML(data.error)}</span></div>`;
    };
    elLcdPanel.querySelectorAll('[data-base]').forEach((b) => {
      b.onclick = () => { state.baseCur = parseInt(b.dataset.base, 10); renderActiveSolverPanel(); };
    });
    $('bn-go').onclick = run;
    $('bn-input').oninput = run;
    run();
  }

  // ---------- Mode 4: Matrix (Rust /api/matrix) ----------
  function renderMatrixPanel() {
    const n = state.matSize;
    const grid = (p, def) => `<div style="display:grid;grid-template-columns:repeat(${n},1fr);gap:2px;">` +
      Array.from({ length: n * n }, (_, k) => {
        const i = Math.floor(k / n), j = k % n;
        return `<input class="solver-input" id="${p}_${i}_${j}" value="${def[k] ?? 0}" style="text-align:center;padding:2px;" />`;
      }).join('') + `</div>`;
    const defA = n === 2 ? [1, 2, 3, 4] : [1, 2, 0, 0, 1, 1, 2, 0, 1];
    const defB = n === 2 ? [5, 6, 7, 8] : [2, 0, 1, 1, 1, 0, 0, 2, 1];
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>4: Ma trận ${n}×${n}</span>
        <div class="solver-tabs">
          <button class="stab${n === 2 ? ' active' : ''}" data-ms="2">2×2</button>
          <button class="stab${n === 3 ? ' active' : ''}" data-ms="3">3×3</button>
        </div>
      </div>
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px;">
        <div><div style="font-size:10px;font-weight:700;">Ma trận A</div>${grid('a', defA)}</div>
        <div><div style="font-size:10px;font-weight:700;">Ma trận B</div>${grid('b', defB)}</div>
      </div>
      <div class="solver-row" style="gap:3px;flex-wrap:wrap;">
        <button id="m-add" class="solver-btn" data-op="add">A+B</button>
        <button class="solver-btn" data-op="sub">A−B</button>
        <button class="solver-btn" data-op="mul">A×B</button>
        <button class="solver-btn" data-op="det">det(A)</button>
        <button class="solver-btn" data-op="inv">A⁻¹</button>
        <button class="solver-btn" data-op="tr">Aᵀ</button>
      </div>
      <div id="mat-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-ms]').forEach((b) => { b.onclick = () => { state.matSize = parseInt(b.dataset.ms, 10); renderActiveSolverPanel(); }; });
    const run = async (op) => {
      const p = { n, op };
      for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) {
        p[`a_${i}_${j}`] = $(`a_${i}_${j}`).value;
        p[`b_${i}_${j}`] = $(`b_${i}_${j}`).value;
      }
      const data = await apiPost('/api/matrix', p);
      $('mat-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk" style="color:#991b1b;">${escHTML(data.error)}</span></div>`;
    };
    elLcdPanel.querySelectorAll('[data-op]').forEach((b) => { b.onclick = () => run(b.dataset.op); });
    run('det');
  }

  // ---------- Mode 5: Vector Oxyz (Rust /api/vector) ----------
  function renderVectorPanel() {
    const d = state.vecDim;
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>5: Vectơ ${d === 2 ? 'Oxy' : 'Oxyz'}</span>
        <div class="solver-tabs">
          <button class="stab${d === 2 ? ' active' : ''}" data-vd="2">2D</button>
          <button class="stab${d === 3 ? ' active' : ''}" data-vd="3">3D</button>
        </div>
      </div>
      <div class="solver-row">
        <span style="font-size:11px;font-weight:700;">u⃗ =</span>
        ${Array.from({ length: d }, (_, i) => `<input id="u${i}" class="solver-input" value="${[1, 2, 2][i]}" style="text-align:center;" />`).join('')}
      </div>
      <div class="solver-row">
        <span style="font-size:11px;font-weight:700;">v⃗ =</span>
        ${Array.from({ length: d }, (_, i) => `<input id="v${i}" class="solver-input" value="${[3, 0, 4][i]}" style="text-align:center;" />`).join('')}
        <button id="vec-calc" class="solver-btn">Tính</button>
      </div>
      <div id="vec-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-vd]').forEach((b) => { b.onclick = () => { state.vecDim = parseInt(b.dataset.vd, 10); renderActiveSolverPanel(); }; });
    const run = async () => {
      const p = { dim: d, angle: state.settings.angleUnit };
      for (let i = 0; i < d; i++) { p[`u${i}`] = $(`u${i}`).value; p[`v${i}`] = $(`v${i}`).value; }
      const data = await apiPost('/api/vector', p);
      $('vec-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk">${escHTML(data.error)}</span></div>`;
    };
    $('vec-calc').onclick = run;
    run();
  }

  // ---------- Mode 6: Statistics Spreadsheet (Rust /api/stats) ----------
  function ensureStatTailRow() {
    const rows = state.statRows;
    if (rows.length === 0 || rows[rows.length - 1].x !== '') rows.push({ x: '', f: '1' });
  }

  async function computeStatsNow() {
    const parts = [];
    for (const r of state.statRows) {
      if (r.x === '') continue;
      parts.push(`${r.x}:${state.statShowFreq ? (r.f || '1') : '1'}`);
    }
    if (parts.length === 0) { showToast('Nhập ít nhất 1 số hạng rồi nhấn ='); return; }
    const data = await apiPost('/api/stats', { data: parts.join(';') });
    if (data.ok) {
      state.statLastRows = data.rows;
      state.statView = 'result';
      renderStatsPanel();
    } else {
      showToast(data.error || 'Lỗi dữ liệu thống kê');
    }
  }

  function handleStatsKey(key) {
    if (state.statView === 'result') {
      if (key === 'AC' || key === 'OPTN' || key === 'LEFT' || key === 'UP') {
        state.statView = 'table';
        renderStatsPanel();
      }
      return;
    }
    if (key === 'OPTN') { computeStatsNow(); return; }
    if (key === 'AC') {
      state.statEditing = false; state.statBuffer = '';
      renderStatsPanel();
      return;
    }
    if (key === 'DEL') {
      if (state.statEditing) {
        state.statBuffer = state.statBuffer.slice(0, -1);
      } else {
        const row = state.statRows[state.statCursor.row];
        if (row && state.statRows.length > 1) {
          state.statRows.splice(state.statCursor.row, 1);
          state.statCursor.row = Math.min(state.statCursor.row, state.statRows.length - 1);
          ensureStatTailRow();
        }
      }
      renderStatsPanel();
      return;
    }
    if (key === 'UP' || key === 'DOWN' || key === 'LEFT' || key === 'RIGHT') {
      if (state.statEditing) commitStatCell(false);
      if (key === 'UP') state.statCursor.row = Math.max(0, state.statCursor.row - 1);
      else if (key === 'DOWN') state.statCursor.row = Math.min(state.statRows.length - 1, state.statCursor.row + 1);
      else if (state.statShowFreq && (key === 'LEFT' || key === 'RIGHT')) {
        state.statCursor.col = state.statCursor.col === 'x' ? 'f' : 'x';
      }
      renderStatsPanel();
      return;
    }
    if (key === 'EQ') {
      if (state.statEditing && state.statBuffer !== '') {
        commitStatCell(true);
      } else {
        computeStatsNow();
      }
      return;
    }
    let ch = null;
    if (/^[0-9]$/.test(key)) ch = key;
    else if (key === 'DOT') ch = '.';
    else if (key === 'NEG' || key === 'SUB') ch = '-';
    if (ch !== null) {
      if (!state.statEditing) { state.statEditing = true; state.statBuffer = ch; }
      else state.statBuffer += ch;
      renderStatsPanel();
    }
  }

  function commitStatCell(advance) {
    const r = state.statRows[state.statCursor.row];
    if (!r) return;
    if (state.statCursor.col === 'x') r.x = state.statBuffer.trim();
    else r.f = state.statBuffer.trim() || '1';
    state.statEditing = false;
    state.statBuffer = '';
    ensureStatTailRow();
    if (advance) {
      if (state.statShowFreq && state.statCursor.col === 'x') {
        state.statCursor.col = 'f';
      } else {
        state.statCursor.col = 'x';
        state.statCursor.row = Math.min(state.statRows.length - 1, state.statCursor.row + 1);
      }
    }
    renderStatsPanel();
  }

  function renderStatsPanel() {
    ensureStatTailRow();
    if (state.statView === 'result') {
      elLcdPanel.innerHTML = `
        <div class="solver-bar">
          <span>6: Kết quả Thống kê (Rust)</span>
          <button id="st-back" class="stab active">← Bảng số</button>
        </div>
        <div class="solver-result">${renderRowsHTML(state.statLastRows || [])}</div>
      `;
      $('st-back').onclick = () => { state.statView = 'table'; renderStatsPanel(); };
      return;
    }
    const countValid = state.statRows.filter((r) => r.x !== '').length;
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>6: Thống kê (${countValid} số)</span>
        <div class="solver-tabs">
          <button id="st-freq" class="stab${state.statShowFreq ? ' active' : ''}">Freq:${state.statShowFreq ? 'ON' : 'OFF'}</button>
          <button id="st-clr" class="stab">Xóa</button>
          <button id="st-calc" class="stab active">OPTN</button>
        </div>
      </div>
      <div class="stat-table-wrap">
        <table class="stat-table">
          <thead><tr><th>#</th><th>x</th>${state.statShowFreq ? '<th>Freq</th>' : ''}</tr></thead>
          <tbody>
            ${state.statRows.map((r, i) => `
              <tr>
                <td class="st-idx">${i + 1}</td>
                <td class="st-cell${state.statCursor.row === i && state.statCursor.col === 'x' ? ' active' : ''}" data-r="${i}" data-c="x">${escHTML(r.x)}</td>
                ${state.statShowFreq ? `<td class="st-cell${state.statCursor.row === i && state.statCursor.col === 'f' ? ' active' : ''}" data-r="${i}" data-c="f">${escHTML(r.x === '' ? '' : r.f)}</td>` : ''}
              </tr>
            `).join('')}
          </tbody>
        </table>
      </div>
      <div class="stat-entry-bar">
        <span>${state.statCursor.col}[${state.statCursor.row + 1}] =</span>
        <span class="stat-entry-val">${state.statEditing ? escHTML(state.statBuffer) + '<span class="m-cursor"></span>' : 'Bấm số rồi = để xuống dòng'}</span>
      </div>
    `;
    $('st-freq').onclick = () => { state.statShowFreq = !state.statShowFreq; state.statCursor.col = 'x'; renderStatsPanel(); };
    $('st-clr').onclick = () => { state.statRows = [{ x: '', f: '1' }]; state.statCursor = { row: 0, col: 'x' }; state.statEditing = false; state.statBuffer = ''; renderStatsPanel(); };
    $('st-calc').onclick = computeStatsNow;
    elLcdPanel.querySelectorAll('.st-cell').forEach((td) => {
      td.onclick = () => {
        if (state.statEditing) commitStatCell(false);
        state.statCursor = { row: parseInt(td.dataset.r, 10), col: td.dataset.c };
        renderStatsPanel();
      };
    });
  }

  // ---------- Mode 7: Table f(x) (Rust /api/table) ----------
  function renderTablePanel() {
    elLcdPanel.innerHTML = `
      <div class="solver-bar"><span>7: Bảng giá trị f(x)</span></div>
      <div class="solver-row">
        <span style="font-size:11px;font-weight:700;">f(x)=</span>
        <input id="tb-fx" class="solver-input" value="x^2 - 2x" />
      </div>
      <div class="solver-row">
        <input id="tb-st" class="solver-input" value="-2" placeholder="Start" style="text-align:center;" />
        <input id="tb-en" class="solver-input" value="4" placeholder="End" style="text-align:center;" />
        <input id="tb-sp" class="solver-input" value="1" placeholder="Step" style="text-align:center;" />
        <button id="tb-run" class="solver-btn">Lập bảng</button>
      </div>
      <div id="tb-res" class="solver-result"></div>
    `;
    const run = async () => {
      const data = await apiPost('/api/table', {
        fx: $('tb-fx').value, start: $('tb-st').value, end: $('tb-en').value, step: $('tb-sp').value, angle: state.settings.angleUnit
      });
      $('tb-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk">${escHTML(data.error)}</span></div>`;
    };
    $('tb-run').onclick = run;
    run();
  }

  // ---------- Mode 8: Equations & Systems (Rust /api/eqn) ----------
  function renderEqnPanel() {
    const t = state.eqnTab;
    let body = '';
    if (t === 'quad') {
      body = `<div class="solver-row">
        <input id="eq-a" class="solver-input" value="1" /><span>x²+</span>
        <input id="eq-b" class="solver-input" value="-5" /><span>x+</span>
        <input id="eq-c" class="solver-input" value="6" /><span>=0</span>
        <button id="eq-solve" class="solver-btn">Giải</button>
      </div>`;
    } else if (t === 'cubic') {
      body = `<div class="solver-row">
        <input id="eq-a" class="solver-input" value="1" />
        <input id="eq-b" class="solver-input" value="-6" />
        <input id="eq-c" class="solver-input" value="11" />
        <input id="eq-d" class="solver-input" value="-6" />
        <button id="eq-solve" class="solver-btn">Giải</button>
      </div>`;
    } else if (t === 'sys2') {
      body = `<div class="solver-row"><input id="a1" class="solver-input" value="2" /><span>x+</span><input id="b1" class="solver-input" value="1" /><span>y=</span><input id="c1" class="solver-input" value="5" /></div>
      <div class="solver-row"><input id="a2" class="solver-input" value="1" /><span>x+</span><input id="b2" class="solver-input" value="-1" /><span>y=</span><input id="c2" class="solver-input" value="1" /><button id="eq-solve" class="solver-btn">Giải</button></div>`;
    } else {
      const def = [[1, 1, 1, 6], [2, -1, 1, 3], [1, 2, -1, 2]];
      body = def.map((row, i) => `<div class="solver-row">${row.map((v, j) => `<input id="m${i}${j}" class="solver-input" value="${v}" style="text-align:center;" />`).join('')}${i === 2 ? '<button id="eq-solve" class="solver-btn">Giải</button>' : ''}</div>`).join('');
    }
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>8: PT / Hệ PT</span>
        <div class="solver-tabs">
          <button class="stab${t === 'quad' ? ' active' : ''}" data-et="quad">Bậc 2</button>
          <button class="stab${t === 'cubic' ? ' active' : ''}" data-et="cubic">Bậc 3</button>
          <button class="stab${t === 'sys2' ? ' active' : ''}" data-et="sys2">Hệ 2</button>
          <button class="stab${t === 'sys3' ? ' active' : ''}" data-et="sys3">Hệ 3</button>
        </div>
      </div>
      ${body}
      <div id="eq-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-et]').forEach((b) => { b.onclick = () => { state.eqnTab = b.dataset.et; renderActiveSolverPanel(); }; });
    const run = async () => {
      const p = { tab: t };
      if (t === 'quad') { p.a = $('eq-a').value; p.b = $('eq-b').value; p.c = $('eq-c').value; }
      else if (t === 'cubic') { p.a = $('eq-a').value; p.b = $('eq-b').value; p.c = $('eq-c').value; p.d = $('eq-d').value; }
      else if (t === 'sys2') { ['a1', 'b1', 'c1', 'a2', 'b2', 'c2'].forEach((k) => p[k] = $(k).value); }
      else { for (let i = 0; i < 3; i++) for (let j = 0; j < 4; j++) p[`m${i}${j}`] = $(`m${i}${j}`).value; }
      const data = await apiPost('/api/eqn', p);
      $('eq-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk">${escHTML(data.error)}</span></div>`;
    };
    $('eq-solve').onclick = run;
    run();
  }

  // ---------- Mode 9: Inequality (Rust /api/ineq) ----------
  function renderIneqPanel() {
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>9: Bất PT bậc ${state.ineqDeg}</span>
        <div class="solver-tabs">
          <button class="stab${state.ineqDeg === 2 ? ' active' : ''}" data-idg="2">Bậc 2</button>
          <button class="stab${state.ineqDeg === 3 ? ' active' : ''}" data-idg="3">Bậc 3</button>
          ${['>', '>=', '<', '<='].map((op) => `<button class="stab${state.ineqOp === op ? ' active' : ''}" data-iop="${op}">${op === '>=' ? '≥' : op === '<=' ? '≤' : op}</button>`).join('')}
        </div>
      </div>
      <div class="solver-row">
        <input id="iq-a" class="solver-input" value="1" />
        <input id="iq-b" class="solver-input" value="-5" />
        <input id="iq-c" class="solver-input" value="6" />
        ${state.ineqDeg === 3 ? '<input id="iq-d" class="solver-input" value="0" />' : ''}
        <button id="iq-go" class="solver-btn">Giải</button>
      </div>
      <div id="iq-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-idg]').forEach((b) => { b.onclick = () => { state.ineqDeg = parseInt(b.dataset.idg, 10); renderActiveSolverPanel(); }; });
    elLcdPanel.querySelectorAll('[data-iop]').forEach((b) => { b.onclick = () => { state.ineqOp = b.dataset.iop; renderActiveSolverPanel(); }; });
    const run = async () => {
      const p = { deg: state.ineqDeg, op: state.ineqOp, a: $('iq-a').value, b: $('iq-b').value, c: $('iq-c').value };
      if (state.ineqDeg === 3) p.d = $('iq-d').value;
      const data = await apiPost('/api/ineq', p);
      $('iq-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk">${escHTML(data.error)}</span></div>`;
    };
    $('iq-go').onclick = run;
    run();
  }

  // ---------- Mode B: TVM Financial (Rust /api/tvm) ----------
  function renderTvmPanel() {
    const t = state.tvmTab;
    let body = '';
    if (t === 'simple') {
      body = `<div class="solver-row">
        <label style="font-size:10px;">Vốn P</label><input id="tv-p" class="solver-input" value="100000000" />
        <label style="font-size:10px;">r%</label><input id="tv-r" class="solver-input" value="6.5" style="max-width:52px;" />
        <label style="font-size:10px;">n</label><input id="tv-n" class="solver-input" value="3" style="max-width:44px;" />
        <button id="tvm-run" class="solver-btn">Tính</button>
      </div>`;
    } else if (t === 'compound') {
      const cm = state.tvmCompMode;
      body = `<div class="solver-tabs" style="margin-bottom:3px;">
        <button class="stab${cm === '0' ? ' active' : ''}" data-cm="0">Tính FV</button>
        <button class="stab${cm === '1' ? ' active' : ''}" data-cm="1">Tính PV</button>
        <button class="stab${cm === '2' ? ' active' : ''}" data-cm="2">Tìm n</button>
      </div>
      <div class="solver-row">
        <input id="tv-v1" class="solver-input" value="100000000" title="${cm === '1' ? 'FV' : 'PV'}" />
        <input id="tv-r" class="solver-input" value="7" style="max-width:46px;" title="Lãi suất r%/năm" />
        ${cm === '2'
          ? '<input id="tv-v2" class="solver-input" value="200000000" title="FV đích" />'
          : '<input id="tv-n" class="solver-input" value="5" style="max-width:40px;" title="Số năm n" />'}
        <input id="tv-m" class="solver-input" value="12" style="max-width:38px;" title="Số kỳ/năm m" />
        <button id="tvm-run" class="solver-btn">Tính</button>
      </div>`;
    } else {
      const pm = state.tvmPerMode;
      body = `<div class="solver-tabs" style="margin-bottom:3px;">
        <button class="stab${pm === 'loan' ? ' active' : ''}" data-pm="loan">Vay trả góp PMT</button>
        <button class="stab${pm === 'save' ? ' active' : ''}" data-pm="save">Gửi góp đều FV</button>
      </div>
      <div class="solver-row">
        <input id="tv-amt" class="solver-input" value="${pm === 'loan' ? '500000000' : '5000000'}" />
        <input id="tv-r" class="solver-input" value="0.8" style="max-width:48px;" title="r%/kỳ" />
        <input id="tv-n" class="solver-input" value="60" style="max-width:44px;" title="Số kỳ" />
        <button id="tvm-run" class="solver-btn">Tính</button>
      </div>`;
    }
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>B: TVM Tài chính</span>
        <div class="solver-tabs">
          <button class="stab${t === 'simple' ? ' active' : ''}" data-tv="simple">1:Lãi đơn</button>
          <button class="stab${t === 'compound' ? ' active' : ''}" data-tv="compound">2:Lãi kép</button>
          <button class="stab${t === 'periodic' ? ' active' : ''}" data-tv="periodic">3:TT kỳ</button>
        </div>
      </div>
      ${body}
      <div id="tvm-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-tv]').forEach((b) => { b.onclick = () => { state.tvmTab = b.dataset.tv; renderActiveSolverPanel(); }; });
    elLcdPanel.querySelectorAll('[data-cm]').forEach((b) => { b.onclick = () => { state.tvmCompMode = b.dataset.cm; renderActiveSolverPanel(); }; });
    elLcdPanel.querySelectorAll('[data-pm]').forEach((b) => { b.onclick = () => { state.tvmPerMode = b.dataset.pm; renderActiveSolverPanel(); }; });
    const run = async () => {
      const p = { tab: t };
      if (t === 'simple') { p.p = $('tv-p').value; p.r = $('tv-r').value; p.n = $('tv-n').value; }
      else if (t === 'compound') {
        p.cm = state.tvmCompMode; p.v1 = $('tv-v1').value; p.r = $('tv-r').value; p.m = $('tv-m').value;
        if ($('tv-n')) p.n = $('tv-n').value;
        if ($('tv-v2')) p.v2 = $('tv-v2').value;
      } else {
        p.pm = state.tvmPerMode; p.amt = $('tv-amt').value; p.r = $('tv-r').value; p.n = $('tv-n').value;
      }
      const data = await apiPost('/api/tvm', p);
      $('tvm-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk">${escHTML(data.error)}</span></div>`;
    };
    $('tvm-run').onclick = run;
    run();
  }

  // ---------- Mode C: GEOM Geometry (Rust /api/geom) ----------
  const GEOM_CONFIGS = {
    dist: {
      subs: [['pts', 'A–B'], ['pt_line2', 'M–Δ 2D'], ['pt_plane', 'M–(P)'], ['pt_line3', 'M–d 3D']],
      fields: {
        pts: [['xA', '1'], ['yA', '2'], ['zA', '3'], ['xB', '4'], ['yB', '6'], ['zB', '3']],
        pt_line2: [['xM', '1'], ['yM', '2'], ['a', '3'], ['b', '4'], ['c', '-1']],
        pt_plane: [['xM', '1'], ['yM', '2'], ['zM', '3'], ['A', '1'], ['B', '-2'], ['C', '2'], ['D', '-1']],
        pt_line3: [['xM', '1'], ['yM', '0'], ['zM', '2'], ['x0', '0'], ['y0', '1'], ['z0', '0'], ['ux', '1'], ['uy', '2'], ['uz', '2']]
      }
    },
    angle: {
      subs: [['lines', '2 đt / 2 MP'], ['line_plane', 'đt & (P)']],
      fields: {
        lines: [['u1', '1'], ['u2', '1'], ['u3', '0'], ['v1', '1'], ['v2', '0'], ['v3', '0']],
        line_plane: [['ux', '1'], ['uy', '1'], ['uz', '1'], ['A', '1'], ['B', '0'], ['C', '0']]
      }
    },
    inter: {
      subs: [['lines2', '2 đt 2D'], ['line_plane', 'd ∩ (P)'], ['plane3', 'MP(A,B,C)']],
      fields: {
        lines2: [['a1', '1'], ['b1', '1'], ['c1', '-3'], ['a2', '1'], ['b2', '-1'], ['c2', '-1']],
        line_plane: [['x0', '1'], ['y0', '0'], ['z0', '0'], ['ux', '1'], ['uy', '1'], ['uz', '1'], ['A', '1'], ['B', '1'], ['C', '1'], ['D', '-4']],
        plane3: [['xA', '1'], ['yA', '0'], ['zA', '0'], ['xB', '0'], ['yB', '1'], ['zB', '0'], ['xC', '0'], ['yC', '0'], ['zC', '1']]
      }
    },
    rel: {
      subs: [['lines2', '2 đt 2D'], ['lines3', '2 đt Oxyz'], ['planes', '2 MP'], ['line_plane', 'd & (P)']],
      fields: {
        lines2: [['a1', '2'], ['b1', '-1'], ['c1', '3'], ['a2', '4'], ['b2', '-2'], ['c2', '-1']],
        lines3: [['x1', '0'], ['y1', '0'], ['z1', '0'], ['u1', '1'], ['u2', '0'], ['u3', '0'], ['x2', '0'], ['y2', '1'], ['z2', '1'], ['v1', '0'], ['v2', '1'], ['v3', '0']],
        planes: [['A1', '1'], ['B1', '-2'], ['C1', '1'], ['D1', '-3'], ['A2', '2'], ['B2', '-4'], ['C2', '2'], ['D2', '5']],
        line_plane: [['x0', '1'], ['y0', '2'], ['z0', '0'], ['ux', '1'], ['uy', '1'], ['uz', '-2'], ['A', '1'], ['B', '1'], ['C', '1'], ['D', '-5']]
      }
    }
  };

  function getGeomSub() {
    if (state.geomTab === 'dist') return state.geomDistSub;
    if (state.geomTab === 'angle') return state.geomAngleSub;
    if (state.geomTab === 'inter') return state.geomInterSub;
    return state.geomRelSub;
  }
  function setGeomSub(v) {
    if (state.geomTab === 'dist') state.geomDistSub = v;
    else if (state.geomTab === 'angle') state.geomAngleSub = v;
    else if (state.geomTab === 'inter') state.geomInterSub = v;
    else state.geomRelSub = v;
  }

  function renderGeomPanel() {
    const cfg = GEOM_CONFIGS[state.geomTab];
    const sub = getGeomSub();
    const fields = cfg.fields[sub] || [];
    elLcdPanel.innerHTML = `
      <div class="solver-bar">
        <span>C: GEOM</span>
        <div class="solver-tabs">
          <button class="stab${state.geomTab === 'dist' ? ' active' : ''}" data-gt="dist">KC</button>
          <button class="stab${state.geomTab === 'angle' ? ' active' : ''}" data-gt="angle">Góc</button>
          <button class="stab${state.geomTab === 'inter' ? ' active' : ''}" data-gt="inter">Giao</button>
          <button class="stab${state.geomTab === 'rel' ? ' active' : ''}" data-gt="rel">VTTĐ</button>
        </div>
      </div>
      <div class="solver-tabs" style="margin-bottom:3px;flex-wrap:wrap;">
        ${cfg.subs.map(([id, lbl]) => `<button class="stab${sub === id ? ' active' : ''}" data-gs="${id}">${lbl}</button>`).join('')}
        <button id="geom-run" class="solver-btn" style="margin-left:auto;padding:2px 8px;">Tính</button>
      </div>
      <div style="display:grid;grid-template-columns:repeat(${fields.length <= 6 ? 3 : 4},1fr);gap:2px;">
        ${fields.map(([lbl, def], idx) => `<div style="display:flex;align-items:center;gap:2px;"><span style="font-size:9px;font-weight:700;min-width:16px;">${lbl}</span><input id="g${idx}" class="solver-input" value="${def}" style="padding:1px 3px;text-align:center;" /></div>`).join('')}
      </div>
      <div id="geom-res" class="solver-result"></div>
    `;
    elLcdPanel.querySelectorAll('[data-gt]').forEach((b) => { b.onclick = () => { state.geomTab = b.dataset.gt; renderActiveSolverPanel(); }; });
    elLcdPanel.querySelectorAll('[data-gs]').forEach((b) => { b.onclick = () => { setGeomSub(b.dataset.gs); renderActiveSolverPanel(); }; });
    const run = async () => {
      const p = { tab: state.geomTab, sub, angle: state.settings.angleUnit };
      fields.forEach((_, idx) => { p[`g${idx}`] = $(`g${idx}`).value; });
      const data = await apiPost('/api/geom', p);
      $('geom-res').innerHTML = data.ok ? renderRowsHTML(data.rows) : `<div class="res-row"><span class="rk" style="color:#991b1b;">${escHTML(data.error)}</span></div>`;
    };
    $('geom-run').onclick = run;
    run();
  }

  // ---------- Modals ----------
  function openModal(title, html) {
    elModalTitle.textContent = title;
    elModalBody.innerHTML = html;
    elModalBackdrop.classList.remove('hidden');
  }
  function closeModal() { elModalBackdrop.classList.add('hidden'); }

  function openCopyrightModal() {
    openModal('Thông báo bản quyền', `
      <div class="copyright-card">
        <div>MYCALC ver1.3.1 (Rust Native)</div>
        <div>Tác giả: Đoàn Khoa Thọ</div>
        <div>THPT Châu Văn Liêm</div>
        <div>Mọi đóng góp ý kiến xin mail về</div>
        <div><a href="mailto:dkthocvl@gmail.com">dkthocvl@gmail.com</a></div>
      </div>
      <div class="modal-actions"><button class="btn-primary" id="cr-ok">Đóng</button></div>
    `);
    $('cr-ok').onclick = closeModal;
  }

  function renderThemeSwatchesHTML(currentTheme) {
    return `<div class="swatch-row">${SHELL_THEMES.map((t) => `
      <button class="swatch-item" data-th="${t.id}" title="${t.name}">
        <span class="swatch${currentTheme === t.id ? ' active' : ''}" style="background:${t.bg};"></span>
        <span>${t.name}</span>
      </button>
    `).join('')}</div>`;
  }

  function openModelModal() {
    const cur = state.settings.model;
    openModal('Kiểu máy & Màu vỏ MYCALC', `
      <div class="set-group"><div class="set-label">Màu vỏ máy</div>${renderThemeSwatchesHTML(state.settings.theme)}</div>
      <div class="set-label">Kiểu máy</div>
      <div class="pill-row">
        <button class="opt-pill${cur === '580x' ? ' active' : ''}" data-md="580x">MYCALC 580X EDU</button>
        <button class="opt-pill${cur === '570s' ? ' active' : ''}" data-md="570s">MYCALC 570S EDU</button>
      </div>
      <div class="modal-actions"><button class="btn-primary" id="md-ok">Xong</button></div>
    `);
    elModalBody.querySelectorAll('[data-th]').forEach((b) => { b.onclick = () => { state.settings.theme = b.dataset.th; saveSettings(); applySettingsToDOM(); openModelModal(); }; });
    elModalBody.querySelectorAll('[data-md]').forEach((b) => { b.onclick = () => { state.settings.model = b.dataset.md; saveSettings(); applySettingsToDOM(); openModelModal(); }; });
    $('md-ok').onclick = closeModal;
  }

  function openSettingsModal() {
    const s = state.settings;
    openModal('Cài đặt MYCALC Rust', `
      <div class="set-group"><div class="set-label">Màu vỏ máy</div>${renderThemeSwatchesHTML(s.theme)}</div>
      <div class="set-group">
        <div class="set-label">Đơn vị góc</div>
        <div class="pill-row">
          ${['DEG', 'RAD', 'GRAD'].map((a) => `<button class="opt-pill${s.angleUnit === a ? ' active' : ''}" data-ang="${a}">${a}</button>`).join('')}
        </div>
      </div>
      <div class="set-group">
        <div class="toggle-row">
          <div><div class="set-label">Âm thanh bấm phím</div></div>
          <label class="switch"><input id="set-snd" type="checkbox" ${s.sound ? 'checked' : ''} /><span class="slider"></span></label>
        </div>
      </div>
      <div class="set-group">
        <div class="toggle-row">
          <div><div class="set-label">Hiện nhật ký phím (Keylog)</div></div>
          <label class="switch"><input id="set-kl" type="checkbox" ${s.showKeylog ? 'checked' : ''} /><span class="slider"></span></label>
        </div>
      </div>
      <div class="modal-actions">
        <button class="btn-secondary" id="set-reset">Đặt lại (Reset)</button>
        <button class="btn-primary" id="set-done">Xong</button>
      </div>
    `);
    elModalBody.querySelectorAll('[data-th]').forEach((b) => { b.onclick = () => { state.settings.theme = b.dataset.th; saveSettings(); applySettingsToDOM(); openSettingsModal(); }; });
    elModalBody.querySelectorAll('[data-ang]').forEach((b) => { b.onclick = () => { state.settings.angleUnit = b.dataset.ang; saveSettings(); applySettingsToDOM(); renderLCD(); openSettingsModal(); }; });
    $('set-snd').onchange = (e) => { state.settings.sound = e.target.checked; saveSettings(); };
    $('set-kl').onchange = (e) => { state.settings.showKeylog = e.target.checked; saveSettings(); applySettingsToDOM(); };
    $('set-reset').onclick = async () => { await resetAllVars(); closeModal(); };
    $('set-done').onclick = closeModal;
  }

  function openUtilsModal() {
    openModal('Tiện ích MYCALC Rust Native', `
      <div class="set-desc">Lõi toán học biên dịch thuần <b>Rust Native</b> (0 thư viện ngoài, tốc độ micro giây).</div>
      <div class="pill-row">
        <button class="opt-pill" id="u-set">Cài đặt & Màu vỏ</button>
        <button class="opt-pill" id="u-kl">${state.settings.showKeylog ? 'Ẩn Keylog' : 'Hiện Keylog'}</button>
        <button class="opt-pill" id="u-cap">Chụp ảnh LCD</button>
        <button class="opt-pill" id="u-about">Bản quyền</button>
      </div>
      <div class="modal-actions"><button class="btn-primary" id="u-close">Đóng</button></div>
    `);
    $('u-set').onclick = openSettingsModal;
    $('u-kl').onclick = () => { state.settings.showKeylog = !state.settings.showKeylog; saveSettings(); applySettingsToDOM(); closeModal(); };
    $('u-cap').onclick = async () => {
      closeModal();
      if (X) {
        await X.exportLCDImage({
          style: state.settings.lcdCaptureStyle,
          modelName: 'MYCALC 580X EDU (Rust)',
          statusText: `Math  ${state.settings.angleUnit}`,
          modeLabel: elModeName.textContent,
          exprText: elLcdExpr.textContent || '',
          resultText: elLcdResult.textContent || ''
        });
        showToast('Đã chụp màn hình LCD!');
      }
    };
    $('u-about').onclick = openCopyrightModal;
    $('u-close').onclick = closeModal;
  }

  async function openFormulasModal() {
    if (!state.formulasCache) {
      const resp = await fetch('/api/formulas');
      const data = await resp.json();
      state.formulasCache = data.items || [];
    }
    const all = state.formulasCache;
    let subj = 'all', q = '';
    const draw = () => {
      const list = all.filter((f) => (subj === 'all' || f.subject === subj) && (!q || f.title.toLowerCase().includes(q) || f.formula.toLowerCase().includes(q)));
      $('for-list').innerHTML = list.map((f) => `
        <div class="info-card">
          <div class="info-card-head"><strong>${escHTML(f.title)}</strong><span class="lvl-tag">${escHTML(f.level)}</span></div>
          <pre class="formula-pre">${escHTML(f.formula)}</pre>
        </div>
      `).join('') || '<div class="set-desc">Không tìm thấy công thức.</div>';
    };
    openModal('Sổ tay Công thức Toán – Lý – Hóa (Rust)', `
      <input id="for-search" class="search-box" placeholder="Tìm nhanh: hằng đẳng thức, đạo hàm, mol, điện trở…" />
      <div class="pill-row">
        <button class="opt-pill active" data-fs="all">Tất cả</button>
        <button class="opt-pill" data-fs="toan">Toán</button>
        <button class="opt-pill" data-fs="ly">Vật Lý</button>
        <button class="opt-pill" data-fs="hoa">Hóa Học</button>
      </div>
      <div id="for-list"></div>
    `);
    $('for-search').oninput = (e) => { q = e.target.value.trim().toLowerCase(); draw(); };
    elModalBody.querySelectorAll('[data-fs]').forEach((b) => {
      b.onclick = () => {
        subj = b.dataset.fs;
        elModalBody.querySelectorAll('[data-fs]').forEach((x) => x.classList.toggle('active', x === b));
        draw();
      };
    });
    draw();
  }

  function openGuidesModal() {
    const list = global.MyCalcGuides || [];
    openModal('Hướng dẫn bấm máy học sinh', list.map((g) => `
      <div class="info-card">
        <div class="info-card-head"><strong>${escHTML(g.title)}</strong><span class="lvl-tag">${escHTML(g.tag)}</span></div>
        <div class="set-desc">${escHTML(g.desc)}</div>
        <div class="guide-steps">${g.steps.map((s) => `<span class="kcap">${escHTML(s)}</span>`).join('')}</div>
      </div>
    `).join(''));
  }

  async function openCalcModal() {
    if (T.isEmpty(state.editor)) { showToast('Nhập biểu thức chứa biến (vd: 2x+3) trước khi nhấn CALC'); return; }
    const used = T.findUsedVariables(state.editor.root);
    if (used.length === 0) { await evaluateCurrentExpression(false); return; }
    openModal('Tính giá trị biểu thức (CALC)', `
      ${used.map((v) => `<div class="prompt-field"><label>${v === 'X' ? 'x' : v} =</label><input id="cv-${v}" type="number" step="any" value="0" /></div>`).join('')}
      <div class="modal-actions"><button class="btn-secondary" id="c-no">Hủy</button><button class="btn-primary" id="c-go">Tính ngay</button></div>
    `);
    $('c-no').onclick = closeModal;
    $('c-go').onclick = async () => {
      for (const v of used) await apiPost('/api/var', { op: 'set', name: v, val: $(`cv-${v}`).value });
      closeModal();
      await evaluateCurrentExpression(false);
    };
  }

  function openSolveModal() {
    if (T.isEmpty(state.editor)) { showToast('Nhập phương trình (vd: 2x+5=17) rồi nhấn SHIFT+CALC'); return; }
    openModal('Giải phương trình tìm x (SOLVE)', `
      <div class="prompt-field"><label>x₀ =</label><input id="solve-x0" type="number" step="any" value="0" /></div>
      <div class="modal-actions"><button class="btn-secondary" id="s-no">Hủy</button><button class="btn-primary" id="s-go">Tìm nghiệm x</button></div>
    `);
    $('s-no').onclick = closeModal;
    $('s-go').onclick = async () => {
      const x0 = $('solve-x0').value || '0';
      closeModal();
      await evaluateCurrentExpression(false, x0);
    };
  }

  async function openRecallModal() {
    const data = await apiPost('/api/var', { op: 'get' });
    openModal('Giá trị các biến nhớ (RECALL)', `
      <div class="solver-result">${renderRowsHTML(data.rows || [])}</div>
      <div class="modal-actions"><button class="btn-primary" id="rc-ok">Đóng</button></div>
    `);
    $('rc-ok').onclick = closeModal;
  }

  function openOptnModal() {
    const fns = [
      ['sinh(', 'sinh'], ['cosh(', 'cosh'], ['tanh(', 'tanh'],
      ['arg(', 'arg'], ['conjg(', 'conjg'], ['ReP(', 'rep'], ['ImP(', 'imp']
    ];
    openModal('Tùy chọn hàm bổ sung (OPTN)', `
      <div class="pill-row">
        ${fns.map(([lbl, fn]) => `<button class="opt-pill" data-ofn="${fn}" data-olbl="${lbl}">${lbl})</button>`).join('')}
      </div>
    `);
    elModalBody.querySelectorAll('[data-ofn]').forEach((b) => {
      b.onclick = () => {
        prepareEditAfterEval(false);
        T.insertFunc(state.editor, b.dataset.ofn, b.dataset.olbl);
        closeModal();
        renderLCD();
      };
    });
  }

  function openConstantsModal() {
    const cs = [
      ['g (Trọng trường)', '9.80665'], ['c (Ánh sáng)', '299792458'], ['h (Planck)', '6.62607015e-34'],
      ['N_A (Avogadro)', '6.02214076e23'], ['R (Khí lý tưởng)', '8.3144626']
    ];
    openModal('Hằng số Khoa học (CONST)', cs.map(([n, v]) => `
      <div class="info-card" style="cursor:pointer;" data-cv="${v}"><strong>${n}</strong><div>${v}</div></div>
    `).join(''));
    elModalBody.querySelectorAll('[data-cv]').forEach((el) => {
      el.onclick = () => {
        prepareEditAfterEval(false);
        for (const ch of el.dataset.cv) T.insertChar(state.editor, ch);
        closeModal();
        renderLCD();
      };
    });
  }

  function openUnitConvModal() {
    openModal('Đổi đơn vị nhanh (CONV)', `
      <div class="set-desc">1 inch = 2.54 cm · 1 rad = 57.29578° · 1 atm = 101325 Pa · 1 eV = 1.60218×10⁻¹⁹ J</div>
      <div class="modal-actions"><button class="btn-primary" id="cv-ok">Đóng</button></div>
    `);
    $('cv-ok').onclick = closeModal;
  }

  async function resetAllVars() {
    await apiPost('/api/var', { op: 'reset' });
    state.hasMem = false;
    T.clear(state.editor);
    state.evaluated = false; state.lastResult = null;
    showToast('Đã đặt lại toàn bộ biến nhớ trong Rust Engine!');
    renderLCD();
  }

  // ---------- Event Binding ----------
  function bindEvents() {
    document.querySelectorAll('[data-key]').forEach((btn) => {
      btn.addEventListener('click', () => handleKey(btn.dataset.key, btn));
    });
    elLcdExpr.addEventListener('click', (e) => {
      if (!state.settings.touchLcd || (state.mode !== '1' && state.mode !== '2')) return;
      const target = e.target.closest('[data-seq]');
      if (target) {
        state.evaluated = false;
        T.setCursorById(state.editor, target.dataset.seq, parseInt(target.dataset.idx, 10));
        renderLCD();
      }
    });
    elFlagAngle.onclick = () => {
      const order = ['DEG', 'RAD', 'GRAD'];
      state.settings.angleUnit = order[(order.indexOf(state.settings.angleUnit) + 1) % 3];
      saveSettings();
      applySettingsToDOM();
      renderLCD();
    };
    $('btn-brand-about').onclick = openCopyrightModal;
    $('btn-open-formulas').onclick = openFormulasModal;
    $('btn-open-guides').onclick = openGuidesModal;
    $('btn-open-models').onclick = openModelModal;
    $('btn-open-utils').onclick = openUtilsModal;
    $('modal-close').onclick = closeModal;
    elModalBackdrop.onclick = (e) => { if (e.target === elModalBackdrop) closeModal(); };
    $('btn-kl-close').onclick = () => { state.settings.showKeylog = false; saveSettings(); applySettingsToDOM(); };
    $('btn-kl-collapse').onclick = () => { elKeylogDock.classList.toggle('collapsed'); requestAnimationFrame(fitCalculatorToViewport); };
    $('btn-kl-undo').onclick = () => { state.keylog.pop(); pushKeylog(''); };
    $('btn-kl-clear').onclick = () => { state.keylog = []; elKeylogCount.textContent = '0 phím'; elKeylogBody.innerHTML = '<span class="keylog-empty">Đã xóa nhật ký phím.</span>'; };
    $('btn-kl-copy').onclick = () => {
      if (navigator.clipboard) navigator.clipboard.writeText(state.keylog.join(' → '));
      showToast('Đã sao chép chuỗi phím!');
    };

    document.addEventListener('keydown', (e) => {
      if (!elModalBackdrop.classList.contains('hidden')) { if (e.key === 'Escape') closeModal(); return; }
      if (document.activeElement && document.activeElement.tagName === 'INPUT') return;
      const map = {
        'Enter': 'EQ', '=': 'EQ', 'Backspace': 'DEL', 'Escape': 'AC',
        'ArrowLeft': 'LEFT', 'ArrowRight': 'RIGHT', 'ArrowUp': 'UP', 'ArrowDown': 'DOWN',
        '+': 'ADD', '-': 'SUB', '*': 'MUL', '/': 'DIV', '.': 'DOT', '(': 'LPAREN', ')': 'RPAREN',
        '^': 'POW', 'x': 'VAR_X', 'm': 'MENU', 's': 'SD'
      };
      if (/^[0-9]$/.test(e.key)) { e.preventDefault(); handleKey(e.key); }
      else if (map[e.key]) { e.preventDefault(); handleKey(map[e.key]); }
    });

    window.addEventListener('resize', fitCalculatorToViewport);
  }

  // ---------- Boot ----------
  applySettingsToDOM();
  bindEvents();
  renderLCD();
  if (elRustPerf) elRustPerf.textContent = 'Rust Native · Sẵn sàng';
})(window);
