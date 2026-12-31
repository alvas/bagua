(() => {
  const { trigrams, hexagrams } = window.BAGUA_DATA;

  // Arrangement indices around compass starting from Top (North/South depending on tradition)
  // Clockwise from top (12 o'clock):
  // Xiantian (先天八卦): Top=乾(0), NE=巽(3), E=坎(4), SE=艮(6), S=坤(1), SW=震(2), W=離(5), NW=兌(7)
  const XIANTIAN_ORDER = [0, 3, 4, 6, 1, 2, 5, 7];
  // Houtian (后天八卦): Top=離(5), NE=坤(1), E=兌(7), SE=乾(0), S=坎(4), SW=艮(6), W=震(2), NW=巽(3)
  const HOUTIAN_ORDER = [5, 1, 7, 0, 4, 6, 2, 3];

  const state = {
    arrangement: 'xiantian',
    selectedTrigramId: 0,
    composerBits: [1, 1, 1, 1, 1, 1], // bottom to top
    modalHexIndex: 0,
    divineLines: [], // { val: 6|7|8|9, coins: [2|3, 2|3, 2|3] }
  };

  // --- Utilities ---
  function trigramById(id) {
    return trigrams[id];
  }

  function findHexagramByBits(bits) {
    return hexagrams.find((h) => h.bits.every((b, i) => b === bits[i]));
  }

  function renderYaoStack(bits, { large = false, changingMask = null } = {}) {
    const cls = large ? 'yao-stack large' : 'yao-stack';
    const bars = bits
      .map((b, i) => {
        const type = b === 1 ? 'yang' : 'yin';
        const ch = changingMask && changingMask[i] ? ' changing' : '';
        return `<div class="yao-bar ${type}${ch}"></div>`;
      })
      .join('');
    return `<div class="${cls}" aria-hidden="true">${bars}</div>`;
  }

  function formatHexagramFullText(h) {
    const up = trigramById(h.upper_trigram);
    const lo = trigramById(h.lower_trigram);
    const lines = h.lines
      .map((line, i) => `${line}\n  《小象》：${h.xiaoxiang[i]}`)
      .join('\n');
    return [
      `第${h.number}卦  ${h.symbol} ${h.name}`,
      `卦象：上${up.name}下${lo.name}（${up.symbol}${lo.symbol} · ${up.nature}${lo.nature}）`,
      `卦辞：${h.judgment.join(' ')}`,
      `《彖》曰：${h.tuan.join(' ')}`,
      `《大象》曰：${h.daxiang}`,
      `爻辞与《小象》：\n${lines}`,
    ].join('\n');
  }

  // --- Theme ---
  const themeToggle = document.getElementById('themeToggle');
  const themeIcon = document.getElementById('themeIcon');
  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    themeIcon.textContent = theme === 'dark' ? '☀️' : '🌙';
    localStorage.setItem('bagua-theme', theme);
  }
  applyTheme(localStorage.getItem('bagua-theme') || 'light');
  themeToggle.addEventListener('click', () => {
    const cur = document.documentElement.getAttribute('data-theme');
    applyTheme(cur === 'dark' ? 'light' : 'dark');
  });

  // --- Navigation ---
  const tabs = document.querySelectorAll('.tab');
  const views = document.querySelectorAll('.view');
  function switchView(name) {
    tabs.forEach((t) => t.classList.toggle('active', t.dataset.view === name));
    views.forEach((v) => v.classList.toggle('active', v.id === `view-${name}`));
  }
  tabs.forEach((t) => t.addEventListener('click', () => switchView(t.dataset.view)));
  document.getElementById('brandHome').addEventListener('click', () => switchView('compass'));

  // --- 1. Bagua Compass ---
  const compassSvg = document.getElementById('baguaCompass');
  const trigramDetail = document.getElementById('trigramDetail');

  function polarToCartesian(r, angleDeg) {
    const rad = ((angleDeg - 90) * Math.PI) / 180;
    return [r * Math.cos(rad), r * Math.sin(rad)];
  }

  function sectorPath(rIn, rOut, aStart, aEnd) {
    const [x1, y1] = polarToCartesian(rOut, aStart);
    const [x2, y2] = polarToCartesian(rOut, aEnd);
    const [x3, y3] = polarToCartesian(rIn, aEnd);
    const [x4, y4] = polarToCartesian(rIn, aStart);
    return `M ${x1} ${y1} A ${rOut} ${rOut} 0 0 1 ${x2} ${y2} L ${x3} ${y3} A ${rIn} ${rIn} 0 0 0 ${x4} ${y4} Z`;
  }

  function renderCompass() {
    const order = state.arrangement === 'xiantian' ? XIANTIAN_ORDER : HOUTIAN_ORDER;
    const sectors = order
      .map((tid, i) => {
        const t = trigramById(tid);
        const centerAngle = i * 45;
        const aStart = centerAngle - 21;
        const aEnd = centerAngle + 21;
        const [gx, gy] = polarToCartesian(162, centerAngle);
        const [nx, ny] = polarToCartesian(116, centerAngle);
        const activeCls = tid === state.selectedTrigramId ? ' active' : '';
        return `
          <g class="sector-group${activeCls}" data-tid="${tid}" tabindex="0" role="button" aria-label="${t.name}卦">
            <path class="sector-bg" d="${sectorPath(86, 200, aStart, aEnd)}" />
            <text x="${gx}" y="${gy}" text-anchor="middle" dominant-baseline="central" font-size="30" fill="currentColor">${t.symbol}</text>
            <text x="${nx}" y="${ny}" text-anchor="middle" dominant-baseline="central" font-size="15" font-weight="600" fill="currentColor">${t.name} · ${t.nature}</text>
          </g>
        `;
      })
      .join('');

    const taiji = `
      <g>
        <circle cx="0" cy="0" r="68" fill="var(--bg-elevated)" stroke="var(--gold)" stroke-width="2" />
        <text x="0" y="2" text-anchor="middle" dominant-baseline="central" font-size="88" fill="var(--accent)">☯</text>
      </g>
    `;

    compassSvg.innerHTML = sectors + taiji;
    compassSvg.querySelectorAll('.sector-group').forEach((g) => {
      const select = () => {
        state.selectedTrigramId = Number(g.dataset.tid);
        renderCompass();
        renderTrigramDetail();
      };
      g.addEventListener('click', select);
      g.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          select();
        }
      });
    });
  }

  function renderTrigramDetail() {
    const t = trigramById(state.selectedTrigramId);
    const asUpper = hexagrams.filter((h) => h.upper_trigram === t.id);
    const asLower = hexagrams.filter((h) => h.lower_trigram === t.id);

    trigramDetail.innerHTML = `
      <div class="trigram-hero">
        <div class="trigram-glyph">${t.symbol}</div>
        <div>
          <h3 style="margin:0;font-family:var(--serif);font-size:1.5rem;">${t.name}卦（${t.pinyin}）</h3>
          <p class="muted">自然意象：${t.nature} · 卦德：${t.attribute}</p>
        </div>
      </div>
      <div class="trigram-meta-grid">
        <div class="meta-pill"><span>五行</span>${t.element}</div>
        <div class="meta-pill"><span>人伦</span>${t.family}</div>
        <div class="meta-pill"><span>先天方位</span>${t.direction_xiantian}</div>
        <div class="meta-pill"><span>后天方位</span>${t.direction_houtian}</div>
      </div>
      <div>
        <div style="font-size:0.85rem;font-weight:600;color:var(--text-muted);">以此为上卦（外卦）：</div>
        <div class="mini-hex-list">
          ${asUpper.map((h) => `<button class="mini-hex-chip" data-hex="${h.number - 1}">${h.symbol} ${h.name}</button>`).join('')}
        </div>
      </div>
      <div style="margin-top:0.9rem;">
        <div style="font-size:0.85rem;font-weight:600;color:var(--text-muted);">以此为下卦（内卦）：</div>
        <div class="mini-hex-list">
          ${asLower.map((h) => `<button class="mini-hex-chip" data-hex="${h.number - 1}">${h.symbol} ${h.name}</button>`).join('')}
        </div>
      </div>
    `;

    trigramDetail.querySelectorAll('.mini-hex-chip').forEach((btn) => {
      btn.addEventListener('click', () => openHexModal(Number(btn.dataset.hex)));
    });
  }

  document.querySelectorAll('.seg-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.seg-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      state.arrangement = btn.dataset.arrangement;
      renderCompass();
    });
  });

  // --- 2. 64 Hexagrams Explorer ---
  const searchInput = document.getElementById('searchInput');
  const upperFilter = document.getElementById('upperFilter');
  const lowerFilter = document.getElementById('lowerFilter');
  const hexagramGrid = document.getElementById('hexagramGrid');
  const hexagramCount = document.getElementById('hexagramCount');

  trigrams.forEach((t) => {
    upperFilter.insertAdjacentHTML('beforeend', `<option value="${t.id}">上卦：${t.symbol} ${t.name}（${t.nature}）</option>`);
    lowerFilter.insertAdjacentHTML('beforeend', `<option value="${t.id}">下卦：${t.symbol} ${t.name}（${t.nature}）</option>`);
  });

  function renderHexagramsGrid() {
    const q = searchInput.value.trim().toLowerCase();
    const uf = upperFilter.value;
    const lf = lowerFilter.value;

    const filtered = hexagrams.filter((h) => {
      if (uf !== '' && h.upper_trigram !== Number(uf)) return false;
      if (lf !== '' && h.lower_trigram !== Number(lf)) return false;
      if (!q) return true;
      return (
        String(h.number) === q ||
        h.name.includes(q) ||
        h.name_simp.includes(q) ||
        h.pinyin.includes(q) ||
        h.symbol === q ||
        h.daxiang.includes(q) ||
        h.judgment.some((j) => j.includes(q)) ||
        h.lines.some((l) => l.includes(q))
      );
    });

    hexagramCount.textContent = `共显示 ${filtered.length} / 64 卦`;
    hexagramGrid.innerHTML = filtered
      .map((h) => {
        const up = trigramById(h.upper_trigram);
        const lo = trigramById(h.lower_trigram);
        return `
          <article class="card hex-card" data-hex="${h.number - 1}" tabindex="0">
            <div class="hex-card-top">
              <span class="hex-num">第 ${h.number} 卦 · ${h.symbol}</span>
              ${renderYaoStack(h.bits)}
            </div>
            <div class="hex-title-row">
              <h3>${h.name}</h3>
              <span class="hex-sub">${up.nature}${lo.nature}${h.name} · 上${up.name}下${lo.name}</span>
            </div>
            <p class="hex-daxiang-preview">${h.daxiang}</p>
          </article>
        `;
      })
      .join('');

    hexagramGrid.querySelectorAll('.hex-card').forEach((card) => {
      const open = () => openHexModal(Number(card.dataset.hex));
      card.addEventListener('click', open);
      card.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          open();
        }
      });
    });
  }

  searchInput.addEventListener('input', renderHexagramsGrid);
  upperFilter.addEventListener('change', renderHexagramsGrid);
  lowerFilter.addEventListener('change', renderHexagramsGrid);

  // --- 3. Interactive Composer ---
  const upperPicker = document.getElementById('upperPicker');
  const lowerPicker = document.getElementById('lowerPicker');
  const interactiveLines = document.getElementById('interactiveLines');
  const composerResult = document.getElementById('composerResult');

  function renderComposer() {
    const lowerBits = state.composerBits.slice(0, 3);
    const upperBits = state.composerBits.slice(3, 6);
    const lowerTri = trigrams.find((t) => t.bits.every((b, i) => b === lowerBits[i]));
    const upperTri = trigrams.find((t) => t.bits.every((b, i) => b === upperBits[i]));

    upperPicker.innerHTML = trigrams
      .map(
        (t) => `<button class="pick-btn${t.id === upperTri.id ? ' active' : ''}" data-id="${t.id}"><span>${t.symbol}</span><span>${t.name}${t.nature}</span></button>`
      )
      .join('');
    lowerPicker.innerHTML = trigrams
      .map(
        (t) => `<button class="pick-btn${t.id === lowerTri.id ? ' active' : ''}" data-id="${t.id}"><span>${t.symbol}</span><span>${t.name}${t.nature}</span></button>`
      )
      .join('');

    upperPicker.querySelectorAll('.pick-btn').forEach((b) => {
      b.addEventListener('click', () => {
        const t = trigramById(Number(b.dataset.id));
        state.composerBits.splice(3, 3, ...t.bits);
        renderComposer();
      });
    });
    lowerPicker.querySelectorAll('.pick-btn').forEach((b) => {
      b.addEventListener('click', () => {
        const t = trigramById(Number(b.dataset.id));
        state.composerBits.splice(0, 3, ...t.bits);
        renderComposer();
      });
    });

    const yaoNames = ['初爻', '二爻', '三爻', '四爻', '五爻', '上爻'];
    interactiveLines.innerHTML = state.composerBits
      .map(
        (b, i) => `
          <button class="line-toggle-btn" data-line="${i}">
            <span>${yaoNames[i]}（${b === 1 ? '阳爻 ⚊' : '阴爻 ⚋'}）</span>
            <span style="width:70px;">${renderYaoStack([b])}</span>
          </button>
        `
      )
      .join('');

    interactiveLines.querySelectorAll('.line-toggle-btn').forEach((b) => {
      b.addEventListener('click', () => {
        const idx = Number(b.dataset.line);
        state.composerBits[idx] = state.composerBits[idx] === 1 ? 0 : 1;
        renderComposer();
      });
    });

    const hex = findHexagramByBits(state.composerBits);
    // Relations: 错卦 (flip all), 综卦 (reverse), 互卦 (2,3,4 lower + 3,4,5 upper in 1-indexed = indices 1,2,3 + 2,3,4)
    const cuo = findHexagramByBits(state.composerBits.map((b) => (b === 1 ? 0 : 1)));
    const zong = findHexagramByBits([...state.composerBits].reverse());
    const hu = findHexagramByBits([
      state.composerBits[1],
      state.composerBits[2],
      state.composerBits[3],
      state.composerBits[2],
      state.composerBits[3],
      state.composerBits[4],
    ]);

    composerResult.innerHTML = `
      <div class="reading-header">
        ${renderYaoStack(hex.bits, { large: true })}
        <div class="reading-title">
          <div class="hex-num">第 ${hex.number} 卦 · ${hex.symbol}</div>
          <h2>${hex.name}（上${upperTri.name}下${lowerTri.name}）</h2>
          <p class="muted">${upperTri.nature}${lowerTri.nature}${hex.name}</p>
        </div>
      </div>
      <div class="classic-block">
        <div class="classic-label">卦辞</div>
        <p class="classic-text">${hex.judgment.join(' ')}</p>
      </div>
      <div class="classic-block">
        <div class="classic-label">《大象》曰</div>
        <p class="classic-text">${hex.daxiang}</p>
      </div>
      <div class="classic-block">
        <div class="classic-label">《彖》曰</div>
        <p class="classic-text">${hex.tuan.join(' ')}</p>
      </div>
      <div class="relation-chips">
        <button class="mini-hex-chip" data-jump-bits="${cuo.bits.join(',')}">错卦：${cuo.symbol} ${cuo.name}</button>
        <button class="mini-hex-chip" data-jump-bits="${zong.bits.join(',')}">综卦：${zong.symbol} ${zong.name}</button>
        <button class="mini-hex-chip" data-jump-bits="${hu.bits.join(',')}">互卦：${hu.symbol} ${hu.name}</button>
        <button class="btn primary small" id="openComposedModal">查看完整爻辞与小象 →</button>
      </div>
    `;

    composerResult.querySelectorAll('[data-jump-bits]').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.composerBits = btn.dataset.jumpBits.split(',').map(Number);
        renderComposer();
      });
    });
    document.getElementById('openComposedModal').addEventListener('click', () => openHexModal(hex.number - 1));
  }

  // --- 4. Divination ---
  const coinsRow = document.getElementById('coinsRow');
  const tossStepBtn = document.getElementById('tossStepBtn');
  const tossAllBtn = document.getElementById('tossAllBtn');
  const resetDivineBtn = document.getElementById('resetDivineBtn');
  const tossProgress = document.getElementById('tossProgress');
  const divineResult = document.getElementById('divineResult');

  function cryptoRandomBit() {
    const arr = new Uint8Array(1);
    window.crypto.getRandomValues(arr);
    return arr[0] & 1;
  }

  function tossThreeCoins() {
    // 3 = yang (front), 2 = yin (back) -> sum in {6,7,8,9}
    const coins = [cryptoRandomBit() ? 3 : 2, cryptoRandomBit() ? 3 : 2, cryptoRandomBit() ? 3 : 2];
    const val = coins[0] + coins[1] + coins[2];
    return { val, coins };
  }

  function animateCoins(coins) {
    const coinEls = coinsRow.querySelectorAll('.coin');
    coinEls.forEach((el, i) => {
      el.classList.remove('spinning');
      void el.offsetWidth;
      el.classList.add('spinning');
      el.innerHTML = `<span>${coins[i] === 3 ? '字' : '背'}</span>`;
    });
  }

  function renderDivineResult() {
    tossProgress.textContent = `${state.divineLines.length}/6`;
    tossStepBtn.disabled = state.divineLines.length >= 6;

    if (state.divineLines.length === 0) {
      divineResult.innerHTML = `<p class="muted" style="text-align:center;">请静心默念所问之事，点击上方按钮掷钱起卦。</p>`;
      return;
    }

    const lineDesc = state.divineLines
      .map((l, i) => {
        const label = { 6: '老阴（变）', 7: '少阳', 8: '少阴', 9: '老阳（变）' }[l.val];
        return `<span class="meta-pill"><span>第${i + 1}爻</span>${label}</span>`;
      })
      .join(' ');

    if (state.divineLines.length < 6) {
      const partialBits = state.divineLines.map((l) => (l.val === 7 || l.val === 9 ? 1 : 0));
      divineResult.innerHTML = `
        <div style="display:flex;flex-direction:column;align-items:center;gap:1rem;">
          ${renderYaoStack(partialBits, { large: true })}
          <div style="display:flex;flex-wrap:wrap;gap:0.4rem;justify-content:center;">${lineDesc}</div>
        </div>
      `;
      return;
    }

    const baseBits = state.divineLines.map((l) => (l.val === 7 || l.val === 9 ? 1 : 0));
    const changingMask = state.divineLines.map((l) => l.val === 6 || l.val === 9);
    const hasChanging = changingMask.some(Boolean);
    const baseHex = findHexagramByBits(baseBits);
    const changedBits = state.divineLines.map((l) => {
      if (l.val === 6) return 1;
      if (l.val === 9) return 0;
      return l.val === 7 ? 1 : 0;
    });
    const changedHex = findHexagramByBits(changedBits);

    divineResult.innerHTML = `
      <div style="display:flex;flex-wrap:wrap;gap:0.4rem;justify-content:center;margin-bottom:1.25rem;">${lineDesc}</div>
      <div class="divine-cards">
        <div class="card" style="padding:1.25rem;">
          <div class="classic-label">本卦（当前之象）</div>
          <div class="reading-header" style="margin:0.75rem 0;">
            ${renderYaoStack(baseBits, { large: true, changingMask })}
            <div class="reading-title">
              <div class="hex-num">第 ${baseHex.number} 卦 · ${baseHex.symbol}</div>
              <h2>${baseHex.name}</h2>
            </div>
          </div>
          <p class="classic-text"><strong>卦辞：</strong>${baseHex.judgment.join(' ')}</p>
          <p class="classic-text" style="margin-top:0.5rem;"><strong>《大象》：</strong>${baseHex.daxiang}</p>
          ${hasChanging ? `<div style="margin-top:0.75rem;"><strong style="color:var(--accent);">动爻：</strong>${changingMask.map((c, i) => (c ? `<div class="yao-line-text" style="margin-top:0.35rem;">${baseHex.lines[i]}</div><div class="yao-xiang-text">${baseHex.xiaoxiang[i]}</div>` : '')).join('')}</div>` : ''}
          <button class="btn secondary small" style="margin-top:1rem;" data-open-hex="${baseHex.number - 1}">查看本卦全文</button>
        </div>

        ${hasChanging ? `
          <div class="card" style="padding:1.25rem;">
            <div class="classic-label">之卦 / 变卦（趋势之象）</div>
            <div class="reading-header" style="margin:0.75rem 0;">
              ${renderYaoStack(changedBits, { large: true })}
              <div class="reading-title">
                <div class="hex-num">第 ${changedHex.number} 卦 · ${changedHex.symbol}</div>
                <h2>${changedHex.name}</h2>
              </div>
            </div>
            <p class="classic-text"><strong>卦辞：</strong>${changedHex.judgment.join(' ')}</p>
            <p class="classic-text" style="margin-top:0.5rem;"><strong>《大象》：</strong>${changedHex.daxiang}</p>
            <button class="btn secondary small" style="margin-top:1rem;" data-open-hex="${changedHex.number - 1}">查看变卦全文</button>
          </div>
        ` : ''}
      </div>
    `;

    divineResult.querySelectorAll('[data-open-hex]').forEach((b) => {
      b.addEventListener('click', () => openHexModal(Number(b.dataset.openHex)));
    });
  }

  tossStepBtn.addEventListener('click', () => {
    if (state.divineLines.length >= 6) return;
    const res = tossThreeCoins();
    animateCoins(res.coins);
    state.divineLines.push(res);
    renderDivineResult();
  });

  tossAllBtn.addEventListener('click', () => {
    state.divineLines = [];
    for (let i = 0; i < 6; i++) {
      state.divineLines.push(tossThreeCoins());
    }
    animateCoins(state.divineLines[5].coins);
    renderDivineResult();
  });

  resetDivineBtn.addEventListener('click', () => {
    state.divineLines = [];
    renderDivineResult();
  });

  // --- Modal ---
  const hexModal = document.getElementById('hexModal');
  const modalBody = document.getElementById('modalBody');
  const closeModalBtn = document.getElementById('closeModalBtn');
  const modalBackdrop = document.getElementById('modalBackdrop');
  const prevHexBtn = document.getElementById('prevHexBtn');
  const nextHexBtn = document.getElementById('nextHexBtn');
  const copyHexBtn = document.getElementById('copyHexBtn');

  function openHexModal(index) {
    state.modalHexIndex = (index + 64) % 64;
    const h = hexagrams[state.modalHexIndex];
    const up = trigramById(h.upper_trigram);
    const lo = trigramById(h.lower_trigram);

    modalBody.innerHTML = `
      <div class="reading-header">
        ${renderYaoStack(h.bits, { large: true })}
        <div class="reading-title">
          <div class="hex-num">周易第 ${h.number} 卦 · ${h.symbol}</div>
          <h2 id="modalTitle">${h.name}</h2>
          <p class="muted">上${up.name}（${up.nature}）下${lo.name}（${lo.nature}） · ${up.symbol}${lo.symbol}</p>
        </div>
      </div>

      <div class="classic-block">
        <div class="classic-label">卦辞（经文）</div>
        <p class="classic-text">${h.judgment.join(' ')}</p>
      </div>

      <div class="classic-block">
        <div class="classic-label">《彖》曰</div>
        <p class="classic-text">${h.tuan.join(' ')}</p>
      </div>

      <div class="classic-block">
        <div class="classic-label">《大象》曰</div>
        <p class="classic-text">${h.daxiang}</p>
      </div>

      <div style="margin-top:1.25rem;">
        <div class="classic-label" style="margin-bottom:0.5rem;">爻辞与《小象》</div>
        ${h.lines
          .map(
            (line, i) => `
              <div class="yao-item">
                <div class="yao-line-text">${line}</div>
                <div class="yao-xiang-text">《小象》：${h.xiaoxiang[i]}</div>
              </div>
            `
          )
          .join('')}
      </div>
    `;

    hexModal.hidden = false;
    copyHexBtn.textContent = '复制经传';
  }

  function closeHexModal() {
    hexModal.hidden = true;
  }

  closeModalBtn.addEventListener('click', closeHexModal);
  modalBackdrop.addEventListener('click', closeHexModal);
  prevHexBtn.addEventListener('click', () => openHexModal(state.modalHexIndex - 1));
  nextHexBtn.addEventListener('click', () => openHexModal(state.modalHexIndex + 1));
  copyHexBtn.addEventListener('click', async () => {
    const h = hexagrams[state.modalHexIndex];
    try {
      await navigator.clipboard.writeText(formatHexagramFullText(h));
      copyHexBtn.textContent = '已复制 ✓';
    } catch {
      copyHexBtn.textContent = '复制失败';
    }
  });

  document.addEventListener('keydown', (e) => {
    if (hexModal.hidden) return;
    if (e.key === 'Escape') closeHexModal();
    if (e.key === 'ArrowLeft') openHexModal(state.modalHexIndex - 1);
    if (e.key === 'ArrowRight') openHexModal(state.modalHexIndex + 1);
  });

  // Initial render
  renderCompass();
  renderTrigramDetail();
  renderHexagramsGrid();
  renderComposer();
  renderDivineResult();
})();
