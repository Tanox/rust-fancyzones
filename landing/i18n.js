/* rust-fancyzones落地页 — 语言切换与截图标签页 */
(function () {
  'use strict';

  var STORAGE_KEY = 'fz-landing-lang';
  var DEFAULT_LANG = 'zh-CN';
  // 语言应用完成后派发，供 landing/theme.js 同步主题按钮的动态标签
  var LANG_EVENT = 'fz:lang-applied';

  // 把浏览器语言或外部参数归一化为支持的语言键
  function normalizeLang(raw) {
    if (!raw) return '';
    var low = String(raw).toLowerCase().replace(/_/g, '-');
    if (low === 'zh-tw' || low === 'zh-hk' || low === 'zh-mo' || low.indexOf('zh-hant') === 0) {
      return 'zh-TW';
    }
    if (low === 'zh' || low.indexOf('zh-cn') === 0 || low.indexOf('zh-hans') === 0 || low.indexOf('zh-sg') === 0) {
      return 'zh-CN';
    }
    if (low.indexOf('ja') === 0) return 'ja';
    if (low.indexOf('en') === 0) return 'en';
    return '';
  }

  // 优先级：?lang= 参数 → localStorage → 浏览器语言 → 默认简体中文
  function detectLang() {
    var fromUrl = normalizeLang(new URLSearchParams(window.location.search).get('lang'));
    if (fromUrl) return fromUrl;
    try {
      var stored = normalizeLang(window.localStorage.getItem(STORAGE_KEY));
      if (stored) return stored;
    } catch (err) {
      /* 隐私模式禁用 localStorage 时忽略 */
    }
    var nav = (navigator.languages && navigator.languages[0]) || navigator.language || '';
    return normalizeLang(nav) || DEFAULT_LANG;
  }

  function getDict(lang) {
    var all = window.FZ_I18N || {};
    return all[lang] || all[DEFAULT_LANG] || null;
  }

  // 应用 data-i18n 文本与 data-i18n-attr="attr:key;attr2:key2"
  function applyTexts(dict) {
    var nodes = document.querySelectorAll('[data-i18n]');
    for (var i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute('data-i18n');
      if (dict[key] != null) nodes[i].textContent = dict[key];
    }
    var attrNodes = document.querySelectorAll('[data-i18n-attr]');
    for (var j = 0; j < attrNodes.length; j++) {
      var pairs = attrNodes[j].getAttribute('data-i18n-attr').split(';');
      for (var p = 0; p < pairs.length; p++) {
        var idx = pairs[p].indexOf(':');
        if (idx < 0) continue;
        var attr = pairs[p].slice(0, idx).trim();
        var akey = pairs[p].slice(idx + 1).trim();
        if (attr && dict[akey] != null) attrNodes[j].setAttribute(attr, dict[akey]);
      }
    }
  }

  function applyMeta(dict) {
    if (dict['meta.title']) document.title = dict['meta.title'];
    var map = [
      ['meta[name="description"]', 'meta.description'],
      ['meta[property="og:title"]', 'meta.ogTitle'],
      ['meta[property="og:description"]', 'meta.ogDescription']
    ];
    for (var i = 0; i < map.length; i++) {
      var el = document.querySelector(map[i][0]);
      if (el && dict[map[i][1]] != null) el.setAttribute('content', dict[map[i][1]]);
    }
  }

  // 通知其它脚本语言已切换（theme.js 据此刷新主题按钮的可访问名称）
  function notifyLangApplied(lang) {
    var event;
    try {
      event = new CustomEvent(LANG_EVENT, { detail: { lang: lang } });
    } catch (err) {
      event = document.createEvent('CustomEvent');
      event.initCustomEvent(LANG_EVENT, false, false, { lang: lang });
    }
    document.dispatchEvent(event);
  }

  function applyLang(lang) {
    var dict = getDict(lang);
    var real = dict ? lang : DEFAULT_LANG;
    document.documentElement.lang = real;
    if (dict) {
      applyTexts(dict);
      applyMeta(dict);
    }
    var select = document.getElementById('lang-select');
    if (select) select.value = real;
    notifyLangApplied(real);
    return real;
  }

  function initLang() {
    var select = document.getElementById('lang-select');
    var lang = applyLang(detectLang());
    if (select) {
      select.value = lang;
      select.addEventListener('change', function () {
        var chosen = applyLang(normalizeLang(select.value) || DEFAULT_LANG);
        try {
          window.localStorage.setItem(STORAGE_KEY, chosen);
        } catch (err) {
          /* 忽略持久化失败 */
        }
      });
    }
  }

  // 设置面板截图：点击 / 方向键切换，保持 roving tabindex
  function initTabs() {
    var tabs = Array.prototype.slice.call(document.querySelectorAll('.shot-tab'));
    if (!tabs.length) return;
    var panels = document.querySelectorAll('.shot-panel');

    function activate(tab, moveFocus) {
      var name = tab.getAttribute('data-shot');
      for (var i = 0; i < tabs.length; i++) {
        var on = tabs[i] === tab;
        tabs[i].setAttribute('aria-selected', on ? 'true' : 'false');
        tabs[i].setAttribute('tabindex', on ? '0' : '-1');
      }
      for (var j = 0; j < panels.length; j++) {
        var show = panels[j].getAttribute('data-shot-panel') === name;
        panels[j].classList.toggle('is-active', show);
        if (show) panels[j].removeAttribute('hidden');
        else panels[j].setAttribute('hidden', '');
      }
      if (moveFocus) tab.focus();
    }

    tabs.forEach(function (tab, index) {
      tab.addEventListener('click', function () {
        activate(tab, false);
      });
      tab.addEventListener('keydown', function (event) {
        var next = null;
        if (event.key === 'ArrowRight') next = tabs[(index + 1) % tabs.length];
        else if (event.key === 'ArrowLeft') next = tabs[(index - 1 + tabs.length) % tabs.length];
        else if (event.key === 'Home') next = tabs[0];
        else if (event.key === 'End') next = tabs[tabs.length - 1];
        if (next) {
          event.preventDefault();
          activate(next, true);
        }
      });
    });
    activate(tabs[0], false);
  }

  function init() {
    initLang();
    initTabs();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
