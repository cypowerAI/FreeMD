/**
 * FreeMD Tauri bridge — exposes the same `window.freemd` surface as the former
 * Electron preload, backed by Tauri `invoke` / `listen`.
 *
 * When running under Electron this module detects the existing `window.freemd`
 * (set by preload.js) and leaves it untouched.
 */
(function () {
  'use strict';

  var isTauri = Boolean(window.__TAURI__ || window.__TAURI_INTERNALS__);
  if (!isTauri || window.freemd) return;
  // 标记运行环境，供渲染层决定图片相对路径是否改写成 file://。
  window.__FREEMD_TAURI__ = true;

  var core = window.__TAURI__.core;
  var eventModule = window.__TAURI__.event;
  var winModule = window.__TAURI__.window;
  var invoke = core.invoke;
  var listen = (eventModule ? eventModule.listen : core.listen);
  var currentWin = winModule ? winModule.getCurrentWindow() : null;

  function subscribe(channel, callback) {
    if (typeof listen !== 'function') return function () {};
    var unlisten = null;
    listen(channel, function (event) {
      callback(event.payload);
    }).then(function (fn) {
      unlisten = fn;
    });
    return function () {
      if (unlisten) unlisten();
    };
  }

  window.freemd = {
    platform: navigator.platform,

    // Tauri v2 attaches the native path to the dropped File when available.
    getPathForFile: function (file) {
      return file && typeof file.path === 'string' ? file.path : '';
    },

    // 把磁盘绝对路径转成 asset 协议 URL，供 <img> 加载文档同目录图片。
    convertFileSrc: function (filePath) {
      if (core && typeof core.convertFileSrc === 'function') return core.convertFileSrc(filePath);
      return filePath;
    },

    info: function () {
      return invoke('app_info');
    },
    welcome: function () {
      return invoke('welcome');
    },
    takeOpenPath: function () {
      return invoke('take_open_path');
    },
    writeLog: function (level, message, stack) {
      return invoke('write_log', { level: level, message: message, stack: stack || '' });
    },

    getSettings: function () {
      return invoke('settings_get');
    },
    setSettings: function (patch) {
      return invoke('settings_set', { patch: patch });
    },
    addRecent: function (filePath) {
      return invoke('recent_add', { filePath: filePath });
    },
    clearRecent: function () {
      return invoke('recent_clear');
    },

    openDialog: function () {
      return invoke('file_open_dialog');
    },
    readFile: function (filePath) {
      return invoke('read_file', { filePath: filePath });
    },
    writeFile: function (filePath, content) {
      return invoke('write_file', { filePath: filePath, content: content });
    },
    saveDialog: function (suggestedName) {
      return invoke('save_dialog', { suggestedName: suggestedName || null });
    },

    openFolderDialog: function () {
      return invoke('folder_open_dialog');
    },
    readTree: function (root) {
      return invoke('read_tree', { root: root });
    },

    savePastedImage: function (dataUrl, docPath) {
      return invoke('save_pasted_image', { dataUrl: dataUrl, docPath: docPath || null });
    },

    openExternal: function (url) {
      return invoke('open_external', { url: url });
    },
    showItemInFolder: function (filePath) {
      return invoke('show_item_in_folder', { path: filePath });
    },
    openPath: function (filePath) {
      return invoke('open_path', { path: filePath });
    },
    confirmUnsaved: function (name) {
      return invoke('confirm_unsaved', { name: name });
    },

    exportPdf: function (payload) {
      return invoke('export_pdf', { payload: payload });
    },
    saveSvg: function (suggestedName, content) {
      return invoke('save_svg', { suggestedName: suggestedName, content: content });
    },

    setTitle: function (title) {
      return invoke('set_title', { title: title || '' });
    },
    confirmClose: function () {
      invoke('write_log', { level: 'INFO', message: 'bridge confirmClose invoked', stack: '' });
      return invoke('close_confirmed');
    },
    windowMinimize: function () {
      if (currentWin) currentWin.minimize();
    },
    windowToggleMaximize: function () {
      if (currentWin) currentWin.toggleMaximize();
    },
    windowClose: function () {
      // 走后端请求关闭，仍会经过未保存确认流程，避免直接 close 被拦截回调死循环。
      invoke('write_log', { level: 'INFO', message: 'bridge windowClose invoked', stack: '' });
      return invoke('request_close');
    },
    isMaximized: function () {
      return currentWin ? currentWin.isMaximized() : Promise.resolve(false);
    },

    onMaximizedChange: function (callback) {
      return subscribe('window:maximized-changed', callback);
    },
    // 测试包暂未移植原生菜单；菜单动作通道保留空订阅，避免渲染进程报错。
    onMenuAction: function () {
      return function () {};
    },
    onOpenPath: function (callback) {
      return subscribe('open-path', callback);
    },
    onCloseRequest: function (callback) {
      return subscribe('request-close', function (payload) {
        invoke('write_log', { level: 'INFO', message: 'bridge onCloseRequest fired', stack: '' });
        callback(payload);
      });
    }
  };
})();
