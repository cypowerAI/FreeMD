'use strict';

/**
 * FreeMD file logger — main-process only.
 *
 * Appends leveled entries to `<userData>/logs/freemd.log`, rotates to
 * `freemd.log.1` once the active file exceeds the size cap. The logger must
 * never throw: a broken log path must not take the app down with it.
 */

const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');

const MAX_SIZE = 2 * 1024 * 1024; // 2 MB per active log file
const LEVELS = ['DEBUG', 'INFO', 'WARN', 'ERROR'];

let queue = [];
let tail = Promise.resolve();

function resolveLogFile() {
  try {
    const { app } = require('electron');
    return path.join(app.getPath('userData'), 'logs', 'freemd.log');
  } catch {
    return path.join(os.tmpdir(), 'freemd.log');
  }
}

function toText(value) {
  if (value instanceof Error) {
    return value.stack || `${value.name || 'Error'}: ${value.message}`;
  }
  if (value === null || value === undefined) return '';
  if (typeof value === 'object') {
    try {
      return JSON.stringify(value);
    } catch {
      return String(value);
    }
  }
  return String(value);
}

function normalizeLevel(level) {
  const upper = String(level || 'INFO').toUpperCase();
  return LEVELS.includes(upper) ? upper : 'INFO';
}

function rotateIfNeeded(file) {
  try {
    const stat = fs.statSync(file);
    if (stat.size < MAX_SIZE) return;
    const backup = `${file}.1`;
    if (fs.existsSync(backup)) fs.unlinkSync(backup);
    fs.renameSync(file, backup);
  } catch {
    /* rotation failure is non-fatal; append below will still try */
  }
}

function appendBatch() {
  if (queue.length === 0) return Promise.resolve();
  const batch = queue.splice(0, queue.length).join('\n') + '\n';
  const file = resolveLogFile();
  try {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    rotateIfNeeded(file);
  } catch {
    /* directory/rotation failure handled below by the append catch */
  }
  return fs.promises.appendFile(file, batch, 'utf8').catch(() => {
    /* disk/path issue: drop this batch rather than crash the app */
  });
}

function write(level, args) {
  const entry = `[${new Date().toISOString()}] [${normalizeLevel(level)}] ${args.map(toText).join(' ')}`;
  queue.push(entry);
  // Chain writes so drain() can wait for the last queued entry to land.
  tail = tail.then(appendBatch);
}

module.exports = {
  debug: (...args) => write('DEBUG', args),
  info: (...args) => write('INFO', args),
  warn: (...args) => write('WARN', args),
  error: (...args) => write('ERROR', args),
  getLogFile: resolveLogFile,
  /** Wait for queued entries to hit disk (used before quitting). */
  async drain() {
    await tail.catch(() => {});
  }
};
