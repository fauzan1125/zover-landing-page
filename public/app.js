(function () {
  const THEME_KEY = 'zover_landing_theme';
  const LANG_KEY = 'zover_landing_lang';

  let currentLang = 'id';
  let translations = {};
  let slides = [];
  let slideIdx = 0;
  let slideTimer = null;
  let isPaused = false;

  function resolveKey(obj, path) {
    return path.split('.').reduce((acc, part) => {
      if (acc === undefined || acc === null) return undefined;
      return acc[part];
    }, obj);
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme === 'dark' ? 'dark' : 'light');
  }

  function initTheme() {
    let saved = null;
    try {
      saved = localStorage.getItem(THEME_KEY);
    } catch (_) {}

    const mq = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
    const initial = (saved === 'dark' || saved === 'light')
      ? saved
      : (mq && mq.matches ? 'dark' : 'light');
    applyTheme(initial);

    if (mq && typeof mq.addEventListener === 'function') {
      mq.addEventListener('change', (ev) => {
        try {
          if (!localStorage.getItem(THEME_KEY)) {
            applyTheme(ev.matches ? 'dark' : 'light');
          }
        } catch (_) {}
      });
    }

    const toggleBtn = document.getElementById('btn-theme-toggle');
    if (toggleBtn) {
      toggleBtn.addEventListener('click', () => {
        const current = document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
        const next = current === 'dark' ? 'light' : 'dark';
        applyTheme(next);
        try {
          localStorage.setItem(THEME_KEY, next);
        } catch (_) {}
      });
    }
  }

  function formatTemplate(tpl, vars) {
    let out = String(tpl || '');
    for (const [k, v] of Object.entries(vars || {})) {
      out = out.replace(new RegExp(`\\{${k}\\}`, 'g'), String(v));
    }
    return out;
  }

  function renderSlide(idx, animate) {
    if (!slides.length) return;
    slideIdx = ((idx % slides.length) + slides.length) % slides.length;
    const slide = slides[slideIdx];
    const pill = document.getElementById('rt-pill');
    const l1 = document.getElementById('rt-line-1');
    const l2 = document.getElementById('rt-line-2');
    const dots = document.querySelectorAll('#rt-dots .rt-dot');

    dots.forEach((dot, i) => {
      dot.setAttribute('aria-selected', i === slideIdx ? 'true' : 'false');
    });

    if (!pill || !l1 || !l2) return;

    const applyText = () => {
      l1.textContent = slide.line1 || '';
      l2.textContent = slide.line2 || '';
    };

    if (!animate) {
      applyText();
      return;
    }

    pill.classList.add('is-flipping');
    setTimeout(() => {
      applyText();
      pill.classList.remove('is-flipping');
    }, 220);
  }

  function renderDots() {
    const container = document.getElementById('rt-dots');
    if (!container) return;
    container.innerHTML = '';
    slides.forEach((_, i) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'rt-dot';
      btn.setAttribute('role', 'tab');
      btn.setAttribute('aria-label', `Slide ${i + 1}`);
      btn.setAttribute('aria-selected', i === slideIdx ? 'true' : 'false');
      btn.addEventListener('click', () => {
        renderSlide(i, true);
        restartSlideTimer();
      });
      container.appendChild(btn);
    });
  }

  function restartSlideTimer() {
    if (slideTimer) clearInterval(slideTimer);
    if (isPaused || slides.length < 2) return;
    slideTimer = setInterval(() => {
      renderSlide(slideIdx + 1, true);
    }, 3000);
  }

  function initRunningTextControls() {
    const toggle = document.getElementById('btn-rt-toggle');
    if (toggle) {
      toggle.addEventListener('click', () => {
        isPaused = !isPaused;
        const dict = translations[currentLang];
        if (dict) {
          toggle.textContent = isPaused
            ? resolveKey(dict, 'runningText.resume')
            : resolveKey(dict, 'runningText.pause');
        }
        if (isPaused && slideTimer) {
          clearInterval(slideTimer);
          slideTimer = null;
        } else {
          restartSlideTimer();
        }
      });
    }
  }

  function applyTranslations(dict) {
    document.documentElement.lang = currentLang;

    const titleVal = resolveKey(dict, 'meta.title');
    if (titleVal) document.title = titleVal;
    const descMeta = document.querySelector('meta[name="description"]');
    const descVal = resolveKey(dict, 'meta.description');
    if (descMeta && descVal) descMeta.setAttribute('content', descVal);

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      const val = resolveKey(dict, key);
      if (typeof val === 'string') {
        el.textContent = val;
      }
    });

    document.querySelectorAll('[data-i18n-aria]').forEach((el) => {
      const key = el.getAttribute('data-i18n-aria');
      const val = resolveKey(dict, key);
      if (typeof val === 'string') {
        el.setAttribute('aria-label', val);
      }
    });

    const toggle = document.getElementById('btn-rt-toggle');
    if (toggle) {
      toggle.textContent = isPaused
        ? resolveKey(dict, 'runningText.resume')
        : resolveKey(dict, 'runningText.pause');
    }

    const nextSlides = resolveKey(dict, 'runningText.slides');
    if (Array.isArray(nextSlides) && nextSlides.length > 0) {
      slides = nextSlides;
      renderDots();
      renderSlide(slideIdx, false);
      restartSlideTimer();
    }
  }

  async function setLanguage(lang) {
    const target = lang === 'en' ? 'en' : 'id';
    currentLang = target;
    try {
      localStorage.setItem(LANG_KEY, target);
    } catch (_) {}

    const idBtn = document.getElementById('btn-lang-id');
    const enBtn = document.getElementById('btn-lang-en');
    if (idBtn) idBtn.setAttribute('aria-pressed', target === 'id' ? 'true' : 'false');
    if (enBtn) enBtn.setAttribute('aria-pressed', target === 'en' ? 'true' : 'false');

    if (!translations[target]) {
      try {
        const res = await fetch(`i18n/${target}.json`, { cache: 'no-cache' });
        if (res.ok) {
          translations[target] = await res.json();
        }
      } catch (_) {}
    }

    if (translations[target]) {
      applyTranslations(translations[target]);
      refreshReleaseAndDownloadsUI();
    }
  }

  let latestVersionData = null;
  let latestDownloadsData = null;

  function updateDownloadCta(btn, metaEl, dict) {
    if (!btn || !metaEl || !dict) return;
    if (latestVersionData && latestVersionData.release_available && latestVersionData.version) {
      const ver = latestVersionData.version;
      btn.href = '/download';
      btn.classList.remove('is-pending');
      btn.removeAttribute('aria-disabled');
      const span = btn.querySelector('span');
      const label = formatTemplate(resolveKey(dict, 'hero.ctaReady'), { version: ver });
      if (span) span.textContent = label;
      else btn.textContent = label;
      metaEl.textContent = formatTemplate(resolveKey(dict, 'hero.metaReady'), { version: ver });
    } else {
      btn.href = '#download';
      btn.classList.add('is-pending');
      btn.setAttribute('aria-disabled', 'true');
      const span = btn.querySelector('span');
      const label = resolveKey(dict, 'hero.ctaPending');
      if (span) span.textContent = label;
      else btn.textContent = label;
      metaEl.textContent = resolveKey(dict, 'hero.metaPending');
    }
  }

  function updateDownloadCount(el, dict) {
    if (!el || !dict) return;
    if (
      latestDownloadsData &&
      latestDownloadsData.available === true &&
      typeof latestDownloadsData.total_downloads === 'number'
    ) {
      const formatted = new Intl.NumberFormat(currentLang === 'en' ? 'en-US' : 'id-ID')
        .format(latestDownloadsData.total_downloads);
      el.textContent = formatTemplate(resolveKey(dict, 'hero.downloadsTotal'), { count: formatted });
      el.hidden = false;
    } else {
      el.textContent = '';
      el.hidden = true;
    }
  }

  function refreshReleaseAndDownloadsUI() {
    const dict = translations[currentLang];
    if (!dict) return;
    updateDownloadCta(
      document.getElementById('hero-download-btn'),
      document.getElementById('hero-release-meta'),
      dict
    );
    updateDownloadCta(
      document.getElementById('section-download-btn'),
      document.getElementById('section-download-meta'),
      dict
    );
    updateDownloadCount(document.getElementById('hero-download-count'), dict);
    updateDownloadCount(document.getElementById('section-download-count'), dict);
  }

  async function loadReleaseAndDownloads() {
    try {
      const [verRes, dlRes] = await Promise.all([
        fetch('/api/version').catch(() => null),
        fetch('/api/downloads').catch(() => null)
      ]);
      if (verRes && verRes.ok) {
        latestVersionData = await verRes.json();
      }
      if (dlRes && dlRes.ok) {
        latestDownloadsData = await dlRes.json();
      }
    } catch (_) {}
    refreshReleaseAndDownloadsUI();
  }

  document.addEventListener('DOMContentLoaded', () => {
    initTheme();
    initRunningTextControls();

    const params = new URLSearchParams(window.location.search || '');
    if (params.get('download') === 'pending') {
      const notice = document.getElementById('pending-notice');
      if (notice) notice.hidden = false;
    }

    const idBtn = document.getElementById('btn-lang-id');
    const enBtn = document.getElementById('btn-lang-en');
    if (idBtn) idBtn.addEventListener('click', () => setLanguage('id'));
    if (enBtn) enBtn.addEventListener('click', () => setLanguage('en'));

    let savedLang = 'id';
    try {
      const stored = localStorage.getItem(LANG_KEY);
      if (stored === 'en' || stored === 'id') savedLang = stored;
    } catch (_) {}

    setLanguage(savedLang);
    loadReleaseAndDownloads();
  });
})();
