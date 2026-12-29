/* rust-fancyzones 落地页 — 深浅色主题切换（首屏渲染前同步应用，避免闪烁） */
(function () {
  'use strict';

  var STORAGE_KEY = 'fz-landing-theme';
  var DARK = 'dark';
  var LIGHT = 'light';
  var THEME_COLOR = { dark: '#070c16', light: '#f4f7fc' };
  // 语言应用完成后由 landing/i18n.js 派发，用来同步按钮的可访问名称
  var LANG_EVENT = 'fz:lang-applied';
  var DEFAULT_LANG = 'zh-CN';
  // 字典未加载（脚本被拦截等）时的保底文案，与 index.html 的静态默认一致
  var FALLBACK_LABEL = { 'theme.toLight': '切换到浅色主题', 'theme.toDark': '切换到深色主题' };

  // 仅接受 light / dark，其余一律忽略
  function normalizeTheme(raw) {
    if (!raw) return '';
    var value = String(raw).toLowerCase();
    if (value === LIGHT || value === DARK) return value;
    return '';
  }

  function systemTheme() {
    try {
      if (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches) {
        return LIGHT;
      }
    } catch (err) {
      /* 不支持 matchMedia 时回退深色 */
    }
    return DARK;
  }

  function storedTheme() {
    try {
      return normalizeTheme(window.localStorage.getItem(STORAGE_KEY));
    } catch (err) {
      return '';
    }
  }

  function saveTheme(theme) {
    try {
      window.localStorage.setItem(STORAGE_KEY, theme);
    } catch (err) {
      /* 隐私模式禁用 localStorage 时忽略 */
    }
  }

  // 优先级：?theme= 参数（仅本次访问）→ localStorage → 系统偏好 → 深色
  function detectTheme() {
    try {
      var fromUrl = normalizeTheme(new URLSearchParams(window.location.search).get('theme'));
      if (fromUrl) return fromUrl;
    } catch (err) {
      /* 忽略旧浏览器不支持 URLSearchParams */
    }
    return storedTheme() || systemTheme();
  }

  function currentTheme() {
    return normalizeTheme(document.documentElement.getAttribute('data-theme')) || DARK;
  }

  // 与 landing/i18n.js 相同的字典查找规则（回退简体中文）
  function currentDict() {
    var all = window.FZ_I18N || {};
    var lang = document.documentElement.lang || DEFAULT_LANG;
    return all[lang] || all[DEFAULT_LANG] || null;
  }

  /*
   * 主题按钮是「动作按钮」：标签始终描述点击后要切换到的目标主题，
   * 因此深色时读作「切换到浅色主题」，浅色时读作「切换到深色主题」。
   */
  function syncToggleLabel(theme) {
    var button = document.getElementById('theme-toggle');
    if (!button) return;
    var real = normalizeTheme(theme) || currentTheme();
    var key = real === LIGHT ? 'theme.toDark' : 'theme.toLight';
    var dict = currentDict();
    var label = (dict && dict[key]) || FALLBACK_LABEL[key] || '';
    if (!label) return;
    button.setAttribute('aria-label', label);
    button.setAttribute('title', label);
  }

  function applyTheme(theme) {
    var real = normalizeTheme(theme) || DARK;
    document.documentElement.setAttribute('data-theme', real);
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute('content', THEME_COLOR[real]);
    var button = document.getElementById('theme-toggle');
    if (button) {
      // 旧缓存页面可能还带 aria-pressed，清掉以免语义含糊
      if (button.hasAttribute('aria-pressed')) button.removeAttribute('aria-pressed');
      syncToggleLabel(real);
    }
    return real;
  }

  function init() {
    var button = document.getElementById('theme-toggle');
    if (!button) return;
    applyTheme(currentTheme());
    button.addEventListener('click', function () {
      var next = currentTheme() === LIGHT ? DARK : LIGHT;
      applyTheme(next); // applyTheme 内部已同步标签
      saveTheme(next);
    });
    // 用户尚未手动选择时跟随系统主题变化
    try {
      var media = window.matchMedia('(prefers-color-scheme: light)');
      var onSystemChange = function () {
        if (!storedTheme()) applyTheme(systemTheme());
      };
      if (media.addEventListener) media.addEventListener('change', onSystemChange);
      else if (media.addListener) media.addListener(onSystemChange);
    } catch (err) {
      /* 忽略 */
    }
  }

  // 语言切换后重新取当前语言的标签（i18n.js 在 applyLang 末尾派发此事件）
  document.addEventListener(LANG_EVENT, function () {
    syncToggleLabel(currentTheme());
  });

  // 尽快写入 data-theme，让首屏直接按目标主题绘制
  applyTheme(detectTheme());
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
