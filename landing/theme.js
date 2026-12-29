/* rust-fancyzones 落地页 — 深浅色主题切换（首屏渲染前同步应用，避免闪烁） */
(function () {
  'use strict';

  var STORAGE_KEY = 'fz-landing-theme';
  var DARK = 'dark';
  var LIGHT = 'light';
  var THEME_COLOR = { dark: '#070c16', light: '#f4f7fc' };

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

  function applyTheme(theme) {
    var real = normalizeTheme(theme) || DARK;
    document.documentElement.setAttribute('data-theme', real);
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute('content', THEME_COLOR[real]);
    var button = document.getElementById('theme-toggle');
    if (button) {
      // 按压状态表示当前是否处于浅色主题
      button.setAttribute('aria-pressed', real === LIGHT ? 'true' : 'false');
    }
    return real;
  }

  function init() {
    var button = document.getElementById('theme-toggle');
    if (!button) return;
    applyTheme(currentTheme());
    button.addEventListener('click', function () {
      var next = currentTheme() === LIGHT ? DARK : LIGHT;
      applyTheme(next);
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

  // 尽快写入 data-theme，让首屏直接按目标主题绘制
  applyTheme(detectTheme());
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
