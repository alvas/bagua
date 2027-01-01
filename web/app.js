(() => {
  const { trigrams, hexagrams } = window.BAGUA_DATA;

  // Arrangement indices around compass starting from Top (North/South depending on tradition)
  // Clockwise from top (12 o'clock):
  // Xiantian (先天八卦): Top=乾(0), NE=巽(3), E=坎(4), SE=艮(6), S=坤(1), SW=震(2), W=離(5), NW=兌(7)
  const XIANTIAN_ORDER = [0, 3, 4, 6, 1, 2, 5, 7];
  const HEXAGRAM_MATRIX_ORDER = [0, 7, 5, 2, 3, 4, 6, 1];
  // Houtian (后天八卦): Top=離(5), NE=坤(1), E=兌(7), SE=乾(0), S=坎(4), SW=艮(6), W=震(2), NW=巽(3)
  const HOUTIAN_ORDER = [5, 1, 7, 0, 4, 6, 2, 3];
  const HEXAGRAM_PINYIN = [
    'qián', 'kūn', 'zhūn', 'méng', 'xū', 'sòng', 'shī', 'bǐ',
    'xiǎo xù', 'lǚ', 'tài', 'pǐ', 'tóng rén', 'dà yǒu', 'qiān', 'yù',
    'suí', 'gǔ', 'lín', 'guān', 'shì hé', 'bì', 'bō', 'fù',
    'wú wàng', 'dà xù', 'yí', 'dà guò', 'kǎn', 'lí', 'xián', 'héng',
    'dùn', 'dà zhuàng', 'jìn', 'míng yí', 'jiā rén', 'kuí', 'jiǎn', 'xiè',
    'sǔn', 'yì', 'guài', 'gòu', 'cuì', 'shēng', 'kùn', 'jǐng',
    'gé', 'dǐng', 'zhèn', 'gèn', 'jiàn', 'guī mèi', 'fēng', 'lǚ',
    'xùn', 'duì', 'huàn', 'jié', 'zhōng fú', 'xiǎo guò', 'jì jì', 'wèi jì',
  ];
  const RARE_CHARACTER_PINYIN = Object.freeze({
    '亨': 'hēng', '貞': 'zhēn', '牝': 'pìn', '攸': 'yōu', '咎': 'jiù', '惕': 'tì',
    '厲': 'lì', '孚': 'fú', '悔': 'huǐ', '馴': 'xùn', '綸': 'lún', '邅': 'zhān',
    '桎': 'zhì', '梏': 'gù', '鞶': 'pán', '褫': 'chǐ', '竄': 'cuàn', '掇': 'duō',
    '臧': 'zāng', '敺': 'qū', '懿': 'yì', '疚': 'jiù', '馮': 'píng', '遐': 'xiá',
    '疇': 'chóu', '啕': 'táo', '遏': 'è', '尫': 'wāng', '裒': 'póu', '盍': 'hé',
    '戠': 'zhí', '嚮': 'xiàng', '胏': 'zǐ', '皤': 'pó', '菑': 'zī', '畬': 'yú',
    '篤': 'dǔ', '豶': 'fén', '稊': 'tí', '牖': 'yǒu', '禔': 'tí', '纆': 'mò',
    '寘': 'zhì', '耋': 'dié', '沱': 'tuó', '蒞': 'lì', '饋': 'kuì', '坼': 'chè',
    '宥': 'yòu', '懲': 'chéng', '頄': 'qiú', '慍': 'yùn', '莧': 'xiàn', '誥': 'gào',
    '蹢': 'zhí', '躅': 'zhú', '覿': 'dí', '蔾': 'lí', '臲': 'niè', '卼': 'wù',
    '瓮': 'wèng', '冽': 'liè', '飪': 'rèn', '鬯': 'chàng', '邇': 'ěr', '躋': 'jī',
    '夤': 'yín', '閽': 'hūn', '薰': 'xūn', '刲': 'kuī', '沬': 'mèi', '咷': 'táo',
    '逖': 'tì', '茀': 'fú', '繻': 'xū', '袽': 'rú', '暉': 'huī', '潛': 'qián',
    '躍': 'yuè', '羣': 'qún', '括': 'kuò', '囊': 'náng', '裳': 'cháng', '桓': 'huán',
    '漣': 'lián', '逋': 'bū', '誡': 'jiè', '茹': 'rú', '彙': 'huì', '莽': 'mǎng',
    '墉': 'yōng', '撝': 'huī', '忒': 'tè', '盥': 'guàn', '顒': 'yóng', '屨': 'jù',
    '戔': 'jiān', '蔑': 'miè', '洊': 'jiàn', '窞': 'dàn', '貳': 'èr', '腓': 'féi',
    '脢': 'méi', '頰': 'jiá', '浚': 'jùn', '羝': 'dī', '蕃': 'fán', '隼': 'sǔn',
    '曷': 'hé', '柅': 'nǐ', '隕': 'yǔn', '齎': 'jī', '洟': 'tì', '紱': 'fú',
    '蒺': 'jí', '藟': 'lěi', '繘': 'yù', '鮒': 'fù', '渫': 'xiè', '甃': 'zhòu',
    '餗': 'sù', '矍': 'jué', '桷': 'jué', '闃': 'qù', '戕': 'qiāng', '輹': 'fù',
    '缶': 'fǒu', '眇': 'miǎo', '祉': 'zhǐ', '翰': 'hàn', '碩': 'shuò', '豕': 'shǐ',
    '悖': 'bèi', '昃': 'zè', '罔': 'wǎng', '箕': 'jī', '劓': 'yì', '遄': 'chuán',
    '臀': 'tún', '禴': 'yuè', '鉉': 'xuàn', '袂': 'mèi', '僕': 'pú', '筮': 'shì',
    '攣': 'luán', '咥': 'dié', '跛': 'bǒ', '愬': 'sù', '翩': 'piān', '轝': 'yú',
    '厥': 'jué', '佑': 'yòu', '冥': 'míng', '嗟': 'jiē', '拇': 'mǔ', '憧': 'chōng',
    '藩': 'fān', '允': 'yǔn', '拯': 'zhěng', '嘻': 'xī', '汔': 'qì', '衎': 'kàn',
    '蔀': 'bù', '瑣': 'suǒ', '卦': 'guà', '爻': 'yáo', '彖': 'tuàn',
    '蓍': 'shī', '揲': 'shé', '扐': 'lè', '奇': 'qí', '衍': 'yǎn',
    '乾': 'qián', '盱': 'xū', '衢': 'qú', '眈': 'dān', '鼫': 'shí',
    '觌': 'dí', '愆': 'qiān', '繫': 'xì', '𧤊': 'shì', '渥': 'wò',
    '澤': 'zé', '譽': 'yù', '賁': 'bì', '殷': 'yīn', '羸': 'léi',
    '妣': 'bǐ', '昧': 'mèi', '眚': 'shěng', '荼': 'tú', '窒': 'zhì',
    '胥': 'xū', '隍': 'huáng', '稷': 'jì', '穫': 'huò', '遯': 'dùn',
    '嚴': 'yán', '遠': 'yuǎn', '義': 'yì', '矣': 'yǐ', '哉': 'zāi',
    '浸': 'jìn',
  });
  const PINYIN_PHRASES = [
    ['剛當位而應', ['gāng', 'dāng', 'wèi', 'ér', 'yìng']],
    ['浸而長', ['jìn', 'ér', 'cháng']],
    ['不惡而嚴', ['bù', 'è', 'ér', 'yán']],
    ['用說桎梏', ['yòng', 'tuō', 'zhì', 'gù']],
    ['車說輹', ['chē', 'tuō', 'fú']],
    ['輿說輹', ['yú', 'tuō', 'fú']],
    ['莫之勝說', ['mò', 'zhī', 'shèng', 'tuō']],
    ['說而應乎乾', ['yuè', 'ér', 'yìng', 'hū', 'qián']],
    ['巽而說行', ['xùn', 'ér', 'yuè', 'xíng']],
    ['說而麗乎明', ['yuè', 'ér', 'lì', 'hū', 'míng']],
    ['文明以說', ['wén', 'míng', 'yǐ', 'yuè']],
    ['說以行險', ['yuè', 'yǐ', 'xíng', 'xiǎn']],
    ['說以先民', ['yuè', 'yǐ', 'xiān', 'mín']],
    ['說以犯難', ['yuè', 'yǐ', 'fàn', 'nàn']],
    ['後說之弧', ['hòu', 'tuō', 'zhī', 'hú']],
    ['后说之弧', ['hòu', 'tuō', 'zhī', 'hú']],
    ['乃徐有說', ['nǎi', 'xú', 'yǒu', 'tuō']],
    ['說而應', ['yuè', 'ér', 'yìng']],
    ['動而說', ['dòng', 'ér', 'yuè']],
    ['說而順', ['yuè', 'ér', 'shùn']],
    ['止而說', ['zhǐ', 'ér', 'yuè']],
    ['順以說', ['shùn', 'yǐ', 'yuè']],
    ['說以利貞', ['yuè', 'yǐ', 'lì', 'zhēn']],
    ['說以動', ['yuè', 'yǐ', 'dòng']],
    ['說而巽', ['yuè', 'ér', 'xùn']],
    ['說之大', ['yuè', 'zhī', 'dà']],
    ['說也', ['yuè', 'yě']],
    ['口說也', ['kǒu', 'shuō', 'yě']],
    ['民說无疆', ['mín', 'yuè', 'wú', 'jiāng']],
    ['健而說', ['jiàn', 'ér', 'yuè']],
    ['險以說', ['xiǎn', 'yǐ', 'yuè']],
    ['吾與爾靡之', ['wú', 'yǔ', 'ěr', 'mǐ', 'zhī']],
    ['無平不陂', ['wú', 'píng', 'bù', 'bēi']],
    ['无平不陂', ['wú', 'píng', 'bù', 'bēi']],
    ['無祇悔', ['wú', 'qí', 'huǐ']],
    ['无祇悔', ['wú', 'qí', 'huǐ']],
    ['虎視眈眈', ['hǔ', 'shì', 'dān', 'dān']],
    ['何天之衢', ['hé', 'tiān', 'zhī', 'qú']],
    ['鼫鼠', ['shí', 'shǔ']],
    ['愆期', ['qiān', 'qī']],
    ['繫于包桑', ['xì', 'yú', 'bāo', 'sāng']],
    ['繫於包桑', ['xì', 'yú', 'bāo', 'sāng']],
    ['宴樂', ['yàn', 'lè']],
    ['作樂', ['zuò', 'yuè']],
    ['其牛𧤊', ['qí', 'niú', 'shì']],
  ];

  const state = {
    arrangement: 'xiantian',
    selectedTrigramId: 0,
    modalHexIndex: 0,
    divineLines: [],
    yarrowStalks: 49,
    yarrowChanges: [],
    yarrowLastChange: null,
    yarrowLastLine: null,
  };
  const isSpinning = true;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  // --- Utilities ---
  function escapeHtml(text) {
    return String(text).replace(/[&<>"']/g, (char) => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      '"': '&quot;',
      "'": '&#39;',
    })[char]);
  }

  function renderPinyinChar(char, pinyin) {
    return `<ruby class="pinyin-char">${escapeHtml(char)}<rt>${pinyin}</rt></ruby>`;
  }

  function renderPinyinText(text) {
    const chars = Array.from(String(text));
    let output = '';
    for (let index = 0; index < chars.length;) {
      const phrase = PINYIN_PHRASES.find(([phraseText]) => {
        const phraseChars = Array.from(phraseText);
        return phraseChars.every((char, offset) => chars[index + offset] === char);
      });
      if (phrase) {
        const phraseChars = Array.from(phrase[0]);
        phraseChars.forEach((char, offset) => {
          output += renderPinyinChar(char, phrase[1][offset]);
        });
        index += phraseChars.length;
      } else {
        const char = chars[index];
        const pinyin = RARE_CHARACTER_PINYIN[char];
        output += pinyin ? renderPinyinChar(char, pinyin) : escapeHtml(char);
        index += 1;
      }
    }
    return output;
  }

  function renderTrigramName(trigram) {
    return `<ruby class="pinyin-char">${escapeHtml(trigram.name)}<rt>${trigram.pinyin}</rt></ruby>`;
  }

  function renderHexagramName(hexagram) {
    const syllables = HEXAGRAM_PINYIN[hexagram.number - 1].split(' ');
    return Array.from(hexagram.name, (char, index) =>
      `<ruby class="pinyin-char">${escapeHtml(char)}<rt>${syllables[index]}</rt></ruby>`
    ).join('');
  }

  function trigramById(id) {
    return trigrams[id];
  }

  function svgElement(tag, attributes = {}, parent = null) {
    const node = document.createElementNS(SVG_NS, tag);
    Object.entries(attributes).forEach(([key, value]) => node.setAttribute(key, String(value)));
    if (parent) parent.appendChild(node);
    return node;
  }

  function polarToCartesian(r, angleDeg) {
    const rad = (angleDeg * Math.PI) / 180;
    return [r * Math.sin(rad), -r * Math.cos(rad)];
  }

  function sectorPath(rIn, rOut, startDeg, endDeg) {
    const [x1, y1] = polarToCartesian(rOut, startDeg);
    const [x2, y2] = polarToCartesian(rOut, endDeg);
    const [x3, y3] = polarToCartesian(rIn, endDeg);
    const [x4, y4] = polarToCartesian(rIn, startDeg);
    return `M ${x1} ${y1} A ${rOut} ${rOut} 0 0 1 ${x2} ${y2} L ${x3} ${y3} A ${rIn} ${rIn} 0 0 0 ${x4} ${y4} Z`;
  }

  function appendTaijiGeometry(parent, radius) {
    const half = radius / 2;
    const eyeRadius = radius * 0.138;
    svgElement('circle', { cx: 0, cy: 0, r: radius, fill: 'var(--svg-taiji-light)' }, parent);
    const path = [
      `M 0 ${-radius}`,
      `A ${radius} ${radius} 0 0 1 0 ${radius}`,
      `A ${half} ${half} 0 0 1 0 0`,
      `A ${half} ${half} 0 0 0 0 ${-radius}`,
      'Z',
    ].join(' ');
    svgElement('path', { d: path, fill: 'var(--svg-taiji-dark)' }, parent);
    svgElement('circle', { cx: 0, cy: half, r: eyeRadius, fill: 'var(--svg-taiji-light)' }, parent);
    svgElement('circle', { cx: 0, cy: -half, r: eyeRadius, fill: 'var(--svg-taiji-dark)' }, parent);
  }

  function createTrigramSVG(id, size = 40, color = 'var(--accent)') {
    const t = trigramById(id);
    const svg = svgElement('svg', { viewBox: '0 0 40 32', width: size, height: (size * 32) / 40, 'aria-hidden': 'true' });
    const ys = [24.5, 16, 7.5];
    t.bits.forEach((isYang, index) => {
      const y = ys[index] - 2.3;
      if (isYang) {
        svgElement('rect', { x: 2, y, width: 36, height: 4.6, rx: 1.5, fill: color }, svg);
      } else {
        svgElement('rect', { x: 2, y, width: 15, height: 4.6, rx: 1.5, fill: color }, svg);
        svgElement('rect', { x: 23, y, width: 15, height: 4.6, rx: 1.5, fill: color }, svg);
      }
    });
    return svg;
  }

  function createHexagramSVG(upperId, lowerId, color = 'var(--text)') {
    const lines = [...trigramById(lowerId).bits, ...trigramById(upperId).bits];
    const svg = svgElement('svg', { viewBox: '0 0 28 30', width: 20, height: 22, 'aria-hidden': 'true' });
    lines.forEach((isYang, index) => {
      const y = 26 - index * 4.7;
      if (isYang) {
        svgElement('rect', { x: 1, y, width: 26, height: 2.2, rx: 0.9, fill: color }, svg);
      } else {
        svgElement('rect', { x: 1, y, width: 10.6, height: 2.2, rx: 0.9, fill: color }, svg);
        svgElement('rect', { x: 16.4, y, width: 10.6, height: 2.2, rx: 0.9, fill: color }, svg);
      }
    });
    return svg;
  }

  function renderBrandTaiji() {
    const svg = svgElement('svg', { viewBox: '-40 -40 80 80', role: 'img', 'aria-label': '太极' });
    appendTaijiGeometry(svg, 36.6);
    svgElement('circle', { cx: 0, cy: 0, r: 36.6, fill: 'none', stroke: 'var(--gold)', 'stroke-width': 2.2 }, svg);
    document.getElementById('brandTaiji').replaceChildren(svg);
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
  const themeChoices = document.querySelectorAll('[data-theme-choice]');
  const siteFavicon = document.getElementById('siteFavicon');
  function updateFavicon(button) {
    const swatch = getComputedStyle(button);
    const light = swatch.getPropertyValue('--swatch-taiji-light').trim();
    const dark = swatch.getPropertyValue('--swatch-taiji-dark').trim();
    const ring = swatch.getPropertyValue('--swatch-ring').trim();
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="29" fill="${light}"/><path d="M32 3a29 29 0 0 1 0 58 14.5 14.5 0 0 1 0-29 14.5 14.5 0 0 0 0-29Z" fill="${dark}"/><circle cx="32" cy="17.5" r="4" fill="${dark}"/><circle cx="32" cy="46.5" r="4" fill="${light}"/><circle cx="32" cy="32" r="29" fill="none" stroke="${ring}" stroke-width="2"/></svg>`;
    siteFavicon.href = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  }
  function applyTheme(theme) {
    if (!['light', 'ink', 'dark'].includes(theme)) theme = 'light';
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('bagua-theme', theme);
    const selectedButton = Array.from(themeChoices).find((button) => button.dataset.themeChoice === theme);
    if (!selectedButton) throw new Error(`Missing palette control for theme: ${theme}`);
    themeChoices.forEach((button) => {
      const selected = button.dataset.themeChoice === theme;
      button.classList.toggle('active', selected);
      button.setAttribute('aria-pressed', String(selected));
    });
    updateFavicon(selectedButton);
  }
  applyTheme(localStorage.getItem('bagua-theme') || 'light');
  themeChoices.forEach((button) => button.addEventListener('click', () => applyTheme(button.dataset.themeChoice)));

  // --- Navigation ---
  const tabs = document.querySelectorAll('.tab');
  const views = document.querySelectorAll('.view');
  const viewNames = new Set(Array.from(tabs, (tab) => tab.dataset.view));
  function switchView(name) {
    const selectedView = viewNames.has(name) ? name : 'compass';
    tabs.forEach((t) => t.classList.toggle('active', t.dataset.view === selectedView));
    views.forEach((v) => v.classList.toggle('active', v.id === `view-${selectedView}`));
    localStorage.setItem('bagua-view', selectedView);
  }
  switchView(localStorage.getItem('bagua-view') || 'compass');
  tabs.forEach((t) => t.addEventListener('click', () => switchView(t.dataset.view)));
  document.getElementById('brandHome').addEventListener('click', () => switchView('compass'));

  // --- 1. Bagua Compass ---
  const compassSvg = document.getElementById('baguaCompass');
  const trigramDetail = document.getElementById('trigramDetail');
  const compassDirections = ['正南', '西南', '正西', '西北', '正北', '东北', '正东', '东南'];
  const elementKeys = { 金: 'metal', 木: 'wood', 水: 'water', 火: 'fire', 土: 'earth' };

  function renderCompass() {
    const order = state.arrangement === 'xiantian' ? XIANTIAN_ORDER : HOUTIAN_ORDER;
    compassSvg.replaceChildren();

    const defs = svgElement('defs', {}, compassSvg);
    const bezelGradient = svgElement('linearGradient', { id: 'bezelGradient', x1: '0%', y1: '0%', x2: '100%', y2: '100%' }, defs);
    svgElement('stop', { offset: '0%', 'stop-color': 'var(--svg-outer-bezel-hi)' }, bezelGradient);
    svgElement('stop', { offset: '48%', 'stop-color': 'var(--svg-outer-bezel)' }, bezelGradient);
    svgElement('stop', { offset: '100%', 'stop-color': 'var(--svg-outer-bezel-hi)' }, bezelGradient);

    const faceDepth = svgElement('radialGradient', { id: 'faceDepth', cx: '50%', cy: '50%', r: '50%' }, defs);
    svgElement('stop', { offset: '0%', 'stop-color': '#000', 'stop-opacity': '0.06' }, faceDepth);
    svgElement('stop', { offset: '75%', 'stop-color': '#000', 'stop-opacity': '0' }, faceDepth);
    svgElement('stop', { offset: '100%', 'stop-color': '#000', 'stop-opacity': '0.09' }, faceDepth);

    const taijiSheen = svgElement('radialGradient', { id: 'taijiSheen', cx: '34%', cy: '28%', r: '72%' }, defs);
    svgElement('stop', { offset: '0%', 'stop-color': '#fff', 'stop-opacity': '0.16' }, taijiSheen);
    svgElement('stop', { offset: '65%', 'stop-color': '#fff', 'stop-opacity': '0' }, taijiSheen);
    svgElement('stop', { offset: '100%', 'stop-color': '#000', 'stop-opacity': '0.14' }, taijiSheen);

    svgElement('circle', { cx: 0, cy: 0, r: 294, fill: 'url(#bezelGradient)' }, compassSvg);
    svgElement('circle', { cx: 0, cy: 0, r: 289, fill: 'var(--svg-degree-bg)' }, compassSvg);

    const ticks = svgElement('g', { 'aria-hidden': 'true' }, compassSvg);
    for (let degree = 0; degree < 360; degree += 5) {
      const isBoundary = (degree - 22.5 + 360) % 45 === 0;
      const isMid = degree % 15 === 0;
      const isCardinal = degree % 90 === 0;
      const [outerX, outerY] = polarToCartesian(287.5, degree);
      const [innerX, innerY] = polarToCartesian(isCardinal ? 273 : isMid ? 276.5 : 281.5, degree);
      svgElement('line', {
        x1: outerX.toFixed(2), y1: outerY.toFixed(2),
        x2: innerX.toFixed(2), y2: innerY.toFixed(2),
        stroke: isCardinal || isMid ? 'var(--svg-degree-major)' : 'var(--svg-degree-tick)',
        'stroke-width': isCardinal ? 1.9 : isMid ? 1.15 : 0.7,
        'stroke-linecap': 'round',
        opacity: isBoundary ? 0.9 : isMid ? 0.85 : 0.52,
      }, ticks);
    }
    svgElement('circle', { cx: 0, cy: 0, r: 266, fill: 'var(--svg-dir-bg)', stroke: 'url(#bezelGradient)', 'stroke-width': 1.4 }, compassSvg);

    for (let index = 0; index < 8; index += 1) {
      const boundary = index * 45 - 22.5;
      const [x1, y1] = polarToCartesian(234, boundary);
      const [x2, y2] = polarToCartesian(289, boundary);
      svgElement('line', {
        x1: x1.toFixed(2), y1: y1.toFixed(2), x2: x2.toFixed(2), y2: y2.toFixed(2),
        stroke: 'var(--svg-sector-divider)', 'stroke-width': 1, opacity: 0.75,
      }, compassSvg);

      const angle = index * 45;
      const [x, y] = polarToCartesian(250, angle);
      const rotation = angle > 90 && angle < 270 ? angle + 180 : angle;
      const label = svgElement('text', {
        x: 0, y: 0,
        transform: `translate(${x.toFixed(2)}, ${y.toFixed(2)}) rotate(${rotation})`,
        'text-anchor': 'middle', 'dominant-baseline': 'central',
        'font-family': 'var(--serif)', 'font-size': index % 2 === 0 ? 14 : 12.2,
        'font-weight': index % 2 === 0 ? 700 : 500, 'letter-spacing': 2.4,
        fill: index % 2 === 0 ? 'var(--svg-dir-cardinal)' : 'var(--svg-dir-text)',
      }, compassSvg);
      label.textContent = compassDirections[index];
    }

    for (let index = 0; index < 4; index += 1) {
      const angle = index * 90;
      const [x, y] = polarToCartesian(289, angle);
      const diamond = svgElement('g', { transform: `translate(${x.toFixed(2)}, ${y.toFixed(2)}) rotate(${angle})` }, compassSvg);
      svgElement('polygon', {
        points: '0,-4.5 3.6,0 0,4.5 -3.6,0',
        fill: 'var(--svg-dir-cardinal)', stroke: 'var(--svg-dir-bg)', 'stroke-width': 0.9,
      }, diamond);
    }

    svgElement('circle', { cx: 0, cy: 0, r: 234, fill: 'none', stroke: 'url(#bezelGradient)', 'stroke-width': 2 }, compassSvg);
    svgElement('circle', { cx: 0, cy: 0, r: 229.5, fill: 'none', stroke: 'var(--svg-sector-divider)', 'stroke-width': 0.8 }, compassSvg);

    const wedges = svgElement('g', {}, compassSvg);
    order.forEach((id, index) => {
      const t = trigramById(id);
      const center = index * 45;
      const start = center - 22.5;
      const end = center + 22.5;
      const active = id === state.selectedTrigramId;
      const wedge = svgElement('g', {
        class: `trigram-wedge${active ? ' active' : ''}`,
        tabindex: 0, role: 'button',
        'aria-label': `${t.name} ${t.pinyin} 卦 ${t.nature} 五行${t.element} ${compassDirections[index]}`,
      }, wedges);

      svgElement('path', {
        class: 'sector-fill', d: sectorPath(144, 229.5, start, end),
        fill: active ? 'var(--svg-sector-active)' : index % 2 === 0 ? 'var(--svg-sector-bg)' : 'var(--svg-sector-alt)',
        stroke: 'var(--svg-sector-divider)', 'stroke-width': 1,
      }, wedge);
      svgElement('path', {
        d: sectorPath(102, 144, start, end),
        fill: active ? 'var(--svg-sector-active)' : 'var(--svg-name-bg)',
        stroke: 'var(--svg-sector-divider)', 'stroke-width': 0.85,
      }, wedge);
      svgElement('path', {
        d: sectorPath(76, 102, start, end),
        fill: active ? 'var(--svg-sector-active)' : 'var(--svg-elem-bg)',
        stroke: 'var(--svg-sector-divider)', 'stroke-width': 0.75,
      }, wedge);

      if (active) {
        svgElement('path', {
          d: sectorPath(146.5, 227, start + 0.7, end - 0.7),
          fill: 'none', stroke: 'var(--accent)', 'stroke-width': 1.6, opacity: 0.82,
        }, wedge);
        const [x, y] = polarToCartesian(232.5, center);
        const pointer = svgElement('g', { transform: `translate(${x.toFixed(2)}, ${y.toFixed(2)}) rotate(${center})` }, wedge);
        svgElement('polygon', {
          points: '0,6 -5,-3 5,-3', fill: 'var(--accent)',
          stroke: 'var(--svg-sector-bg)', 'stroke-width': 0.8,
        }, pointer);
      }

      const bars = svgElement('g', { transform: `rotate(${center})` }, wedge);
      [165, 186, 207].forEach((radius, lineIndex) => {
        const y = -radius - 4.75;
        const isYang = t.bits[lineIndex] === 1;
        const fill = active ? 'var(--svg-bar-active)' : 'var(--svg-bar)';
        if (isYang) {
          svgElement('rect', { class: 'bar-rect', x: -31, y, width: 62, height: 9.5, rx: 2, fill }, bars);
        } else {
          svgElement('rect', { class: 'bar-rect', x: -31, y, width: 25, height: 9.5, rx: 2, fill }, bars);
          svgElement('rect', { class: 'bar-rect', x: 6, y, width: 25, height: 9.5, rx: 2, fill }, bars);
        }
      });

      const [nameX, nameY] = polarToCartesian(123, center);
      const textRotation = center > 90 && center < 270 ? center + 180 : center;
      const name = svgElement('text', {
        x: 0, y: 0,
        transform: `translate(${nameX.toFixed(2)}, ${nameY.toFixed(2)}) rotate(${textRotation})`,
        'text-anchor': 'middle', 'dominant-baseline': 'central', 'font-family': 'var(--serif)',
      }, wedge);
      const trigramName = svgElement('tspan', {
        class: 'name-fill', 'font-size': 19, 'font-weight': 700,
        fill: active ? 'var(--accent)' : 'var(--svg-name-text)',
      }, name);
      trigramName.textContent = t.name;
      const separator = svgElement('tspan', { 'font-size': 12, fill: 'var(--gold)', dx: 3 }, name);
      separator.textContent = '·';
      const nature = svgElement('tspan', {
        'font-size': 13.5, 'font-weight': 500,
        fill: active ? 'var(--accent)' : 'var(--svg-name-sub)', dx: 3,
      }, name);
      nature.textContent = t.nature;
      const pronunciation = svgElement('tspan', {
        x: 0, dy: 11, 'font-size': 7.5, 'font-family': 'var(--sans)',
        'font-weight': 500, 'letter-spacing': 0.2,
        fill: active ? 'var(--accent)' : 'var(--svg-name-sub)',
      }, name);
      pronunciation.textContent = t.pinyin;

      const [elementX, elementY] = polarToCartesian(89, center);
      const elementLabel = svgElement('g', {
        transform: `translate(${elementX.toFixed(2)}, ${elementY.toFixed(2)}) rotate(${textRotation})`,
      }, wedge);
      svgElement('circle', {
        cx: -10, cy: 0, r: 3.2, fill: `var(--el-${elementKeys[t.element]})`,
      }, elementLabel);
      const elementText = svgElement('text', {
        x: 5, y: 0.5, 'text-anchor': 'middle', 'dominant-baseline': 'central',
        'font-family': 'var(--serif)', 'font-size': 12, 'font-weight': 600,
        fill: `var(--el-${elementKeys[t.element]})`,
      }, elementLabel);
      elementText.textContent = t.element;

      const select = () => {
        state.selectedTrigramId = id;
        renderCompass();
        renderTrigramDetail();
      };
      wedge.addEventListener('click', select);
      wedge.addEventListener('keydown', (event) => {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          select();
        }
      });
    });

    svgElement('circle', { cx: 0, cy: 0, r: 144, fill: 'none', stroke: 'url(#bezelGradient)', 'stroke-width': 1.3 }, compassSvg);
    svgElement('circle', { cx: 0, cy: 0, r: 102, fill: 'none', stroke: 'var(--svg-sector-divider)', 'stroke-width': 1 }, compassSvg);
    svgElement('circle', { cx: 0, cy: 0, r: 294, fill: 'url(#faceDepth)', 'pointer-events': 'none' }, compassSvg);
    svgElement('circle', { cx: 0, cy: 0, r: 76, fill: 'url(#bezelGradient)' }, compassSvg);

    for (let index = 0; index < 8; index += 1) {
      const [x, y] = polarToCartesian(74, index * 45);
      svgElement('circle', { cx: x.toFixed(2), cy: y.toFixed(2), r: 1.05, fill: 'var(--svg-dir-bg)', opacity: 0.88 }, compassSvg);
    }

    const taiji = svgElement('g', { class: isSpinning ? 'taiji-spin' : '' }, compassSvg);
    appendTaijiGeometry(taiji, 71.6);
    svgElement('circle', { cx: 0, cy: 0, r: 71.6, fill: 'url(#taijiSheen)', 'pointer-events': 'none' }, compassSvg);
    svgElement('circle', {
      cx: 0, cy: 0, r: 71.6, fill: 'none',
      stroke: 'var(--svg-taiji-ring)', 'stroke-width': 1, opacity: 0.9,
    }, compassSvg);
  }

  function renderTrigramDetail() {
    const t = trigramById(state.selectedTrigramId);
    const asUpper = hexagrams.filter((h) => h.upper_trigram === t.id);
    const asLower = hexagrams.filter((h) => h.lower_trigram === t.id);
    trigramDetail.innerHTML = `
      <div class="trigram-hero">
        <div class="trigram-emblem" id="trigramEmblem"></div>
        <div>
          <h3>${renderTrigramName(t)}卦</h3>
          <p class="muted">自然意象：${renderPinyinText(t.nature)} · 卦德：${t.attribute === '說' ? renderPinyinChar(t.attribute, 'yuè') : renderPinyinText(t.attribute)}</p>
        </div>
      </div>
      <div class="trigram-meta-grid">
        <div class="meta-pill"><span>五行</span><strong>${renderPinyinText(t.element)}</strong></div>
        <div class="meta-pill"><span>人伦</span><strong>${renderPinyinText(t.family)}</strong></div>
        <div class="meta-pill"><span>先天方位</span><strong>${renderPinyinText(t.direction_xiantian)}</strong></div>
        <div class="meta-pill"><span>后天方位</span><strong>${renderPinyinText(t.direction_houtian)}</strong></div>
      </div>
      <section class="mini-hex-group">
        <div class="mini-hex-group-title"><span>以此为上卦（外卦）</span><span>8 重卦</span></div>
        <div id="upperHexagrams" class="mini-hex-list"></div>
      </section>
      <section class="mini-hex-group">
        <div class="mini-hex-group-title"><span>以此为下卦（内卦）</span><span>8 重卦</span></div>
        <div id="lowerHexagrams" class="mini-hex-list"></div>
      </section>
    `;

    document.getElementById('trigramEmblem').appendChild(createTrigramSVG(t.id, 42));
    const upperList = document.getElementById('upperHexagrams');
    const lowerList = document.getElementById('lowerHexagrams');

    function appendHexagramButton(container, h) {
      const button = document.createElement('button');
      button.className = 'mini-hex-chip';
      button.type = 'button';
      button.setAttribute('aria-label', `第 ${h.number} 卦 ${h.name} ${HEXAGRAM_PINYIN[h.number - 1]}`);
      button.appendChild(createHexagramSVG(h.upper_trigram, h.lower_trigram));
      const label = document.createElement('span');
      const name = document.createElement('span');
      name.className = 'hex-chip-name';
      name.innerHTML = renderHexagramName(h);
      const pair = document.createElement('span');
      pair.className = 'hex-chip-pair';
      pair.innerHTML = `${renderPinyinText(trigramById(h.upper_trigram).nature)}${renderPinyinText(trigramById(h.lower_trigram).nature)}`;
      label.append(name, pair);
      button.appendChild(label);
      button.addEventListener('click', () => openHexModal(h.number - 1));
      container.appendChild(button);
    }

    asUpper.forEach((h) => appendHexagramButton(upperList, h));
    asLower.forEach((h) => appendHexagramButton(lowerList, h));
  }

  document.querySelectorAll('.arrangement-controls .seg-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      document.querySelectorAll('.arrangement-controls .seg-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      state.arrangement = btn.dataset.arrangement;
      document.getElementById('compassCaption').textContent =
        state.arrangement === 'xiantian'
          ? '伏羲先天方位 · 上南下北左东右西'
          : '文王后天方位 · 离南坎北震东兑西';
      renderCompass();
    });
  });

  // --- 2. 64 Hexagrams Explorer ---
  const searchInput = document.getElementById('searchInput');
  const upperFilter = document.getElementById('upperFilter');
  const lowerFilter = document.getElementById('lowerFilter');
  const hexagramRing = document.getElementById('hexagramRing');
  const hexagramMatrix = document.getElementById('hexagramMatrix');
  const hexagramPreview = document.getElementById('hexagramPreview');
  const hexagramCount = document.getElementById('hexagramCount');

  trigrams.forEach((t) => {
    upperFilter.insertAdjacentHTML('beforeend', `<option value="${t.id}">上卦：${t.symbol} ${t.name} ${t.pinyin}（${t.nature}）</option>`);
    lowerFilter.insertAdjacentHTML('beforeend', `<option value="${t.id}">下卦：${t.symbol} ${t.name} ${t.pinyin}（${t.nature}）</option>`);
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

    const matches = new Set(filtered.map((h) => h.number - 1));
    const matchByTrigrams = new Map(
      hexagrams.map((h) => [`${h.upper_trigram}:${h.lower_trigram}`, h])
    );
    hexagramCount.textContent = `共显示 ${filtered.length} / 64 卦 · 朱砂标记八纯卦`;
    hexagramPreview.hidden = true;
    hexagramRing.replaceChildren();
    hexagramMatrix.replaceChildren();

    svgElement('circle', {
      cx: 450, cy: 450, r: 390, fill: 'none',
      stroke: 'var(--border)', 'stroke-width': 1,
    }, hexagramRing);
    svgElement('circle', {
      cx: 450, cy: 450, r: 405, fill: 'none',
      stroke: 'var(--border-strong)', 'stroke-width': 1.2,
    }, hexagramRing);

    const bindPreview = (element, index) => {
      const reveal = () => {
        const h = hexagrams[index];
        const upper = trigramById(h.upper_trigram);
        const lower = trigramById(h.lower_trigram);
        hexagramPreview.innerHTML = `
          <div class="hexagram-preview-header">
            <div>
              <span class="hex-num">第 ${h.number} 卦 · ${h.symbol}</span>
              <h3>${renderHexagramName(h)}</h3>
            </div>
            ${renderYaoStack(h.bits)}
          </div>
          <p class="hexagram-preview-trigrams">上${renderTrigramName(upper)}（${renderPinyinText(upper.nature)}）下${renderTrigramName(lower)}（${renderPinyinText(lower.nature)}）</p>
          <p class="hexagram-preview-judgment"><strong>卦辞</strong>${renderPinyinText(h.judgment.join(' '))}</p>
          <span class="hexagram-preview-hint">点击卦象查看全文</span>
        `;
        hexagramPreview.hidden = false;
      };
      const dismiss = () => {
        if (!element.matches(':hover, :focus')) hexagramPreview.hidden = true;
      };
      element.setAttribute('aria-describedby', 'hexagramPreview');
      element.addEventListener('mouseenter', reveal);
      element.addEventListener('mouseleave', dismiss);
      element.addEventListener('focus', reveal);
      element.addEventListener('blur', dismiss);
    };

    hexagrams.forEach((h, index) => {
      const isMatch = matches.has(index);
      const pure = h.upper_trigram === h.lower_trigram;
      const angle = (index * 360) / hexagrams.length;
      const entry = svgElement('g', {
        class: `hexagram-ring-entry${pure ? ' pure' : ''}${isMatch ? '' : ' hexagram-filtered-out'}`,
        transform: `translate(450 450) rotate(${angle})`,
        tabindex: isMatch ? 0 : -1,
        role: 'button',
        'aria-label': `第 ${h.number} 卦 ${h.name}${isMatch ? '' : '（不符合当前筛选）'}`,
        'aria-disabled': !isMatch,
        'aria-hidden': !isMatch,
        'data-hex': index,
      }, hexagramRing);
      const symbol = svgElement('g', { transform: 'translate(0 -355)' }, entry);
      svgElement('circle', { class: 'hexagram-ring-hit', cx: 0, cy: 0, r: 17 }, symbol);

      h.bits.forEach((isYang, lineIndex) => {
        const y = 12 - lineIndex * 4.8;
        const segments = isYang ? [[-9, 18]] : [[-9, 7.2], [1.8, 7.2]];
        segments.forEach(([x, width]) => {
          svgElement('rect', {
            class: 'hexagram-ring-line',
            x, y: y - 1, width, height: 2, rx: 0.8,
          }, symbol);
        });
      });

      const flip = angle > 90 && angle < 270 ? 180 : 0;
      const label = svgElement('text', {
        class: 'hexagram-ring-name',
        x: 0, y: -423,
        transform: `rotate(${flip} 0 -423)`,
        'text-anchor': 'middle',
        'dominant-baseline': 'central',
      }, entry);
      label.textContent = h.name;

      if (isMatch) {
        bindPreview(entry, index);
        entry.addEventListener('click', () => openHexModal(index));
        entry.addEventListener('keydown', (event) => {
          if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            openHexModal(index);
          }
        });
      }
    });

    HEXAGRAM_MATRIX_ORDER.forEach((upperId) => {
      HEXAGRAM_MATRIX_ORDER.forEach((lowerId) => {
        const h = matchByTrigrams.get(`${upperId}:${lowerId}`);
        if (!h) return;

        const index = h.number - 1;
        const isMatch = matches.has(index);
        const pure = upperId === lowerId;
        const upper = trigramById(upperId);
        const lower = trigramById(lowerId);
        const cell = document.createElement('button');
        cell.type = 'button';
        cell.className = `hexagram-cell${pure ? ' pure' : ''}${isMatch ? '' : ' hexagram-filtered-out'}`;
        cell.dataset.hex = String(index);
        cell.setAttribute('aria-label', `第 ${h.number} 卦 ${h.name}，上${upper.name}下${lower.name}`);
        if (!isMatch) {
          cell.tabIndex = -1;
          cell.setAttribute('aria-disabled', 'true');
          cell.setAttribute('aria-hidden', 'true');
        }

        const number = document.createElement('span');
        number.className = 'hexagram-cell-number';
        number.textContent = String(h.number).padStart(2, '0');
        const symbol = createHexagramSVG(upperId, lowerId);
        symbol.classList.add('hexagram-cell-symbol');
        const name = document.createElement('span');
        name.className = 'hexagram-cell-name';
        name.textContent = h.name;
        cell.append(number, symbol, name);
        hexagramMatrix.appendChild(cell);

        if (isMatch) {
          bindPreview(cell, index);
          cell.addEventListener('click', () => openHexModal(index));
        }
      });
    });
  }

  searchInput.addEventListener('input', renderHexagramsGrid);
  upperFilter.addEventListener('change', renderHexagramsGrid);
  lowerFilter.addEventListener('change', renderHexagramsGrid);

  // --- 3. Divination ---
  const tossStepBtn = document.getElementById('tossStepBtn');
  const tossAllBtn = document.getElementById('tossAllBtn');
  const resetDivineBtn = document.getElementById('resetDivineBtn');
  const tossProgress = document.getElementById('tossProgress');
  const divineResult = document.getElementById('divineResult');
  const divinePreview = document.getElementById('divinePreview');
  const yarrowVisual = document.getElementById('yarrowVisual');
  const yarrowCount = document.getElementById('yarrowCount');
  const yarrowChangeCount = document.getElementById('yarrowChangeCount');
  const yarrowStatus = document.getElementById('yarrowStatus');
  const yarrowLineNames = { 6: '老阴（变）', 7: '少阳', 8: '少阴', 9: '老阳（变）' };

  function performYarrowChange(stalkCount) {
    const sides = new Uint8Array(stalkCount);
    let leftCount = 0;
    let rightCount = 0;

    do {
      window.crypto.getRandomValues(sides);
      leftCount = sides.reduce((sum, side) => sum + (side & 1), 0);
      rightCount = stalkCount - leftCount;
    } while (leftCount === 0 || rightCount < 5);

    // The suspended stalk comes from the right pile; a zero remainder counts as four.
    const leftRemainder = leftCount % 4 || 4;
    const rightRemainder = (rightCount - 1) % 4 || 4;
    const removed = 1 + leftRemainder + rightRemainder;
    const remaining = stalkCount - removed;
    if (remaining % 4 !== 0 || remaining < 24 || remaining > 48) {
      throw new Error(`Invalid yarrow-stalk count after a change: ${remaining}`);
    }

    return {
      leftCount,
      rightCount,
      leftRemainder,
      rightRemainder,
      removed,
      remaining,
      leftAfter: leftCount - leftRemainder,
      rightAfter: rightCount - 1 - rightRemainder,
    };
  }

  function renderYarrowVisual(change = null) {
    yarrowVisual.replaceChildren();
    const leftCount = change ? change.leftAfter : 24;
    const rightCount = change ? change.rightAfter : 25;
    const drawPile = (count, startX) => {
      const pile = svgElement('g', {}, yarrowVisual);
      const spacing = Math.min(4.2, 104 / Math.max(count - 1, 1));
      for (let index = 0; index < count; index += 1) {
        const x = startX + index * spacing;
        const top = 35 + (index % 4) * 2;
        const bottom = 144 - (index % 3) * 2;
        svgElement('line', {
          class: 'yarrow-stalk',
          x1: x.toFixed(2), y1: top,
          x2: (x + 2.5).toFixed(2), y2: bottom,
          'stroke-width': 1.7,
          opacity: 0.6 + (index % 4) * 0.1,
        }, pile);
      }
    };
    const addLabel = (x, y, text, anchor = 'middle') => {
      const label = svgElement('text', {
        class: 'yarrow-pile-label', x, y, 'text-anchor': anchor,
      }, yarrowVisual);
      label.textContent = text;
    };

    drawPile(leftCount, 30);
    drawPile(rightCount, 346);
    svgElement('line', { class: 'yarrow-floor', x1: 20, y1: 153, x2: 160, y2: 153 }, yarrowVisual);
    svgElement('line', { class: 'yarrow-floor', x1: 320, y1: 153, x2: 460, y2: 153 }, yarrowVisual);
    addLabel(90, 174, `左营 · ${leftCount}策`);
    addLabel(390, 174, `右营 · ${rightCount}策`);

    if (change) {
      svgElement('line', {
        class: 'yarrow-stalk hanging',
        x1: 239, y1: 35, x2: 241, y2: 145, 'stroke-width': 3,
      }, yarrowVisual);
      addLabel(240, 25, '挂一');
    } else {
      addLabel(240, 92, '四十九策');
    }
  }

  function advanceYarrowChange() {
    const change = performYarrowChange(state.yarrowStalks);
    state.yarrowStalks = change.remaining;
    state.yarrowChanges.push(change);

    if (state.yarrowChanges.length === 3) {
      const line = { val: state.yarrowStalks / 4, changes: [...state.yarrowChanges] };
      state.divineLines.push(line);
      state.yarrowLastLine = line;
      state.yarrowChanges = [];
      state.yarrowStalks = 49;
      state.yarrowLastChange = null;
    } else {
      state.yarrowLastChange = change;
    }
  }

  function renderYarrowStage() {
    const changeCount = state.divineLines.length * 3 + state.yarrowChanges.length;
    tossProgress.textContent = `${changeCount} / 18 变`;
    yarrowCount.textContent = String(state.yarrowStalks);
    yarrowChangeCount.textContent = `${state.yarrowChanges.length} / 3 变`;
    tossStepBtn.disabled = state.divineLines.length >= 6;
    tossAllBtn.disabled = state.divineLines.length >= 6;
    tossStepBtn.textContent = `演下一变（${changeCount}/18）`;
    renderYarrowVisual(state.yarrowLastChange);

    if (state.divineLines.length === 6) {
      yarrowStatus.innerHTML = renderPinyinText('十八变已毕，六爻成卦。可查看本卦、动爻与之卦。');
    } else if (state.yarrowChanges.length > 0) {
      const change = state.yarrowLastChange;
      yarrowStatus.innerHTML = renderPinyinText(`第${state.divineLines.length + 1}爻 · 第${state.yarrowChanges.length}变：分二为左${change.leftCount}策、右${change.rightCount}策；挂一；左扐${change.leftRemainder}策、右扐${change.rightRemainder}策，去${change.removed}策，余${change.remaining}策。`);
    } else if (state.yarrowLastLine) {
      const removals = state.yarrowLastLine.changes.map((change) => change.removed).join('、');
      yarrowStatus.innerHTML = renderPinyinText(`第${state.divineLines.length}爻三变成${yarrowLineNames[state.yarrowLastLine.val]}（${state.yarrowLastLine.val}）；三变各去${removals}策，余策归整为四十九，继续演下一爻。`);
    } else {
      yarrowStatus.innerHTML = renderPinyinText('静心默念所问之事，点击下方按钮开始分蓍。');
    }
  }

  function renderDivineResult() {
    if (state.divineLines.length === 0 && state.yarrowChanges.length === 0) {
      divinePreview.innerHTML = '<p class="yarrow-preview-empty">卦象与爻辞将在此显示。</p>';
      divineResult.innerHTML = '';
      return;
    }

    const lineDesc = state.divineLines
      .map((l, i) => {
        return `<span class="meta-pill"><span>${renderPinyinText(`第${i + 1}爻`)}</span>${yarrowLineNames[l.val]}</span>`;
      })
      .join(' ');

    if (state.divineLines.length < 6) {
      const partialBits = state.divineLines.map((l) => (l.val === 7 || l.val === 9 ? 1 : 0));
      divinePreview.innerHTML = `
        <div class="yarrow-preview-progress">
          <div>
            <strong>${state.divineLines.length > 0 ? `已成 ${state.divineLines.length} 爻` : `正在演第 ${state.divineLines.length + 1} 爻`}</strong>
            ${lineDesc ? `<div class="yarrow-preview-lines">${lineDesc}</div>` : ''}
          </div>
          ${partialBits.length > 0 ? renderYaoStack(partialBits) : '<span class="yarrow-preview-pending">三变成爻</span>'}
        </div>
        <p class="yarrow-preview-note">${state.yarrowChanges.length > 0
          ? `第${state.divineLines.length + 1}爻进行中 · 再演 ${3 - state.yarrowChanges.length} 变`
          : '完成十八变后，呈现本卦与之卦。'}</p>
      `;
      divineResult.innerHTML = '';
      return;
    }

    divinePreview.innerHTML = '<p class="yarrow-preview-done">六爻已成 · 本卦与之卦见下方</p>';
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
              <h2>${renderHexagramName(baseHex)}</h2>
            </div>
          </div>
          <p class="classic-text"><strong>卦辞：</strong>${renderPinyinText(baseHex.judgment.join(' '))}</p>
          <p class="classic-text" style="margin-top:0.5rem;"><strong>《大象》：</strong>${renderPinyinText(baseHex.daxiang)}</p>
          ${hasChanging ? `<div style="margin-top:0.75rem;"><strong style="color:var(--accent);">动爻：</strong>${changingMask.map((c, i) => (c ? `<div class="yao-line-text" style="margin-top:0.35rem;">${renderPinyinText(baseHex.lines[i])}</div><div class="yao-xiang-text">${renderPinyinText(baseHex.xiaoxiang[i])}</div>` : '')).join('')}</div>` : ''}
          <button class="btn secondary small" style="margin-top:1rem;" data-open-hex="${baseHex.number - 1}">查看本卦全文</button>
        </div>

        ${hasChanging ? `
          <div class="card" style="padding:1.25rem;">
            <div class="classic-label">之卦 / 变卦（趋势之象）</div>
            <div class="reading-header" style="margin:0.75rem 0;">
              ${renderYaoStack(changedBits, { large: true })}
              <div class="reading-title">
                <div class="hex-num">第 ${changedHex.number} 卦 · ${changedHex.symbol}</div>
                <h2>${renderHexagramName(changedHex)}</h2>
              </div>
            </div>
            <p class="classic-text"><strong>卦辞：</strong>${renderPinyinText(changedHex.judgment.join(' '))}</p>
            <p class="classic-text" style="margin-top:0.5rem;"><strong>《大象》：</strong>${renderPinyinText(changedHex.daxiang)}</p>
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
    advanceYarrowChange();
    renderYarrowStage();
    renderDivineResult();
  });

  tossAllBtn.addEventListener('click', () => {
    while (state.divineLines.length < 6) advanceYarrowChange();
    renderYarrowStage();
    renderDivineResult();
  });

  resetDivineBtn.addEventListener('click', () => {
    state.divineLines = [];
    state.yarrowStalks = 49;
    state.yarrowChanges = [];
    state.yarrowLastChange = null;
    state.yarrowLastLine = null;
    renderYarrowStage();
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
    hexagramPreview.hidden = true;
    state.modalHexIndex = (index + 64) % 64;
    const h = hexagrams[state.modalHexIndex];
    const up = trigramById(h.upper_trigram);
    const lo = trigramById(h.lower_trigram);

    modalBody.innerHTML = `
      <div class="reading-header">
        ${renderYaoStack(h.bits, { large: true })}
        <div class="reading-title">
          <div class="hex-num">周易第 ${h.number} 卦 · ${h.symbol}</div>
          <h2 id="modalTitle">${renderHexagramName(h)}</h2>
          <p class="muted">上${renderTrigramName(up)}（${renderPinyinText(up.nature)}）下${renderTrigramName(lo)}（${renderPinyinText(lo.nature)}） · ${up.symbol}${lo.symbol}</p>
        </div>
      </div>

      <div class="classic-block">
        <div class="classic-label">卦辞（经文）</div>
        <p class="classic-text">${renderPinyinText(h.judgment.join(' '))}</p>
      </div>

      <div class="classic-block">
        <div class="classic-label">${renderPinyinText('《彖》曰')}</div>
        <p class="classic-text">${renderPinyinText(h.tuan.join(' '))}</p>
      </div>

      <div class="classic-block">
        <div class="classic-label">《大象》曰</div>
        <p class="classic-text">${renderPinyinText(h.daxiang)}</p>
      </div>

      <div style="margin-top:1.25rem;">
        <div class="classic-label" style="margin-bottom:0.5rem;">${renderPinyinText('爻辞与《小象》')}</div>
        ${h.lines
          .map(
            (line, i) => `
              <div class="yao-item">
                <div class="yao-line-text">${renderPinyinText(line)}</div>
                <div class="yao-xiang-text">《小象》：${renderPinyinText(h.xiaoxiang[i])}</div>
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
  renderBrandTaiji();
  renderCompass();
  renderTrigramDetail();
  renderHexagramsGrid();
  renderYarrowStage();
  renderDivineResult();
})();
