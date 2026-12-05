'use strict';

const strings = {
  es: {
    cpu: 'Procesador', memory: 'Memoria', disk: 'Almacenamiento', system: 'Sistema',
    battery: 'Batería', links: 'Accesos rápidos', notes: 'Notas', tasks: 'Tareas',
    theme: 'Tema', dark: 'Oscuro', light: 'Claro', auto: 'Del sistema',
    hostname: 'Equipo', distro: 'Distribución', kernel: 'Kernel', uptime: 'En marcha',
    na: 'Sin datos', noBattery: 'Batería no detectada', noDisks: 'Sin discos configurados',
    noLinks: 'Sin accesos configurados', empty: 'Sin módulos configurados', noTasks: 'Sin tareas',
    add: 'Añadir', remove: 'Eliminar', newTask: 'Nueva tarea', noteHint: 'Escribe una nota…',
    loadError: 'No se pudo cargar el panel.', refreshError: 'No se pudieron actualizar las métricas. Se reintentará automáticamente.',
    storageError: 'El navegador no pudo guardar los cambios.',
    charging: 'Cargando', discharging: 'Descargando', full: 'Completa', 'not charging': 'Sin cargar',
  },
  en: {
    cpu: 'CPU', memory: 'Memory', disk: 'Storage', system: 'System',
    battery: 'Battery', links: 'Quick links', notes: 'Notes', tasks: 'Tasks',
    theme: 'Theme', dark: 'Dark', light: 'Light', auto: 'System',
    hostname: 'Host', distro: 'Distribution', kernel: 'Kernel', uptime: 'Uptime',
    na: 'Unavailable', noBattery: 'No battery detected', noDisks: 'No disks configured',
    noLinks: 'No links configured', empty: 'No widgets configured', noTasks: 'No tasks',
    add: 'Add', remove: 'Delete', newTask: 'New task', noteHint: 'Write a note…',
    loadError: 'Could not load the dashboard.', refreshError: 'Could not refresh system metrics. Retrying automatically.',
    storageError: 'The browser could not save your changes.',
    charging: 'Charging', discharging: 'Discharging', full: 'Full', 'not charging': 'Not charging',
  },
};

let labels = strings.es;
let language = 'es';
const status = document.querySelector('#status');
const grid = document.querySelector('#grid');
const storagePrefix = 'personal-panel.';
const messages = new Map();

function report(key, message) {
  if (message) messages.set(key, message);
  else messages.delete(key);
  status.textContent = [...messages.values()].join(' ');
}

function saved(key, fallback) {
  try {
    return JSON.parse(localStorage.getItem(storagePrefix + key)) ?? fallback;
  } catch {
    return fallback;
  }
}

function save(key, value) {
  try {
    localStorage.setItem(storagePrefix + key, JSON.stringify(value));
    report('storage');
  } catch {
    report('storage', labels.storageError);
  }
}

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

async function request(path) {
  const response = await fetch(path, {signal: AbortSignal.timeout(8000)});
  if (!response.ok) throw new Error(String(response.status));
  return response.json();
}

function number(value, options) {
  return new Intl.NumberFormat(language, options).format(value);
}

function bytes(value) {
  const units = ['B', 'KiB', 'MiB', 'GiB', 'TiB', 'PiB'];
  const index = value > 0 ? Math.min(units.length - 1, Math.floor(Math.log(value) / Math.log(1024))) : 0;
  return `${number(value / 1024 ** index, {maximumFractionDigits: 1})} ${units[index]}`;
}

function gauge(container, value, label, detail) {
  if (value == null) {
    container.append(element('p', labels.na, 'detail'));
    return;
  }
  const opts = {style: 'percent', maximumFractionDigits: 1};
  const progress = element('progress');
  progress.max = 100;
  progress.value = value;
  progress.setAttribute('aria-label', label);
  container.append(element('div', number(value / 100, opts), 'number'), progress);
  if (detail) container.append(element('p', detail, 'detail'));
}

function resource(container, usage, label) {
  gauge(container, usage?.percent, label, usage && `${bytes(usage.used)} / ${bytes(usage.total)}`);
}

function duration(seconds) {
  if (seconds == null) return labels.na;
  const parts = [[86400, 'day'], [3600, 'hour'], [60, 'minute']];
  return parts.filter(([unit]) => seconds >= unit || unit === 60)
    .map(([unit, name]) => number(Math.floor(seconds / unit) % (unit === 86400 ? Infinity : unit === 3600 ? 24 : 60), {
      style: 'unit', unit: name, unitDisplay: 'narrow',
    })).join(' ');
}

function renderMetric(widget, body, data) {
  body.replaceChildren();
  switch (widget) {
    case 'cpu':
      gauge(body, data, labels.cpu);
      break;
    case 'memory':
      resource(body, data, labels.memory);
      break;
    case 'disk':
      if (!data?.length) body.append(element('p', labels.noDisks, 'detail'));
      for (const disk of data ?? []) {
        body.append(element('h3', disk.path));
        resource(body, disk.usage, disk.path);
      }
      break;
    case 'system': {
      const list = element('dl');
      for (const key of ['hostname', 'distro', 'kernel', 'uptime']) {
        const value = key === 'uptime' ? duration(data?.[key]) : data?.[key] ?? labels.na;
        list.append(element('dt', labels[key]), element('dd', value));
      }
      body.append(list);
      break;
    }
    case 'battery':
      if (!data?.length) body.append(element('p', labels.noBattery, 'detail'));
      for (const battery of data ?? []) {
        body.append(element('h3', battery.name));
        const key = battery.status?.toLowerCase();
        const state = Object.hasOwn(labels, key) ? labels[key] : battery.status;
        gauge(body, battery.percent, battery.name, state);
      }
      break;
  }
}

function renderLinks(body, links) {
  const groups = new Map();
  for (const link of links) {
    if (!groups.has(link.group)) groups.set(link.group, []);
    groups.get(link.group).push(link);
  }
  if (!groups.size) body.append(element('p', labels.noLinks, 'detail'));
  for (const [group, entries] of groups) {
    if (group) body.append(element('h3', group));
    const shortcuts = element('div', undefined, 'shortcuts');
    for (const entry of entries) {
      const link = element('a', entry.name);
      link.href = entry.url;
      shortcuts.append(link);
    }
    body.append(shortcuts);
  }
}

function renderNotes(body) {
  const note = element('textarea');
  const previous = saved('notes', '');
  note.value = typeof previous === 'string' ? previous : '';
  note.placeholder = labels.noteHint;
  note.setAttribute('aria-label', labels.notes);
  note.addEventListener('input', () => save('notes', note.value));
  body.append(note);
}

function renderTasks(body) {
  const initial = saved('tasks', []);
  const tasks = Array.isArray(initial)
    ? initial.filter(task => task && typeof task.text === 'string' && typeof task.done === 'boolean')
    : [];

  const form = element('form');
  const input = element('input');
  input.type = 'text';
  input.required = true;
  input.maxLength = 200;
  input.placeholder = labels.newTask;
  input.setAttribute('aria-label', labels.newTask);
  const add = element('button', labels.add);
  form.append(input, add);
  const list = element('ul');
  const empty = element('p', labels.noTasks, 'detail');
  body.append(form, empty, list);

  function render() {
    list.replaceChildren();
    empty.hidden = tasks.length > 0;
    for (const [index, task] of tasks.entries()) {
      const row = element('li');
      const label = element('label');
      const check = element('input');
      check.type = 'checkbox';
      check.checked = task.done;
      check.addEventListener('change', () => {
        task.done = check.checked;
        save('tasks', tasks);
      });
      label.append(check, element('span', task.text));
      const remove = element('button', labels.remove);
      remove.setAttribute('aria-label', `${labels.remove} · ${task.text}`);
      remove.addEventListener('click', () => {
        tasks.splice(index, 1);
        save('tasks', tasks);
        render();
        (list.children[Math.min(index, tasks.length - 1)]?.querySelector('button') ?? input).focus();
      });
      row.append(label, remove);
      list.append(row);
    }
  }

  form.addEventListener('submit', event => {
    event.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    tasks.push({text, done: false});
    save('tasks', tasks);
    input.value = '';
    input.focus();
    render();
  });
  render();
}

function setupTheme(config) {
  const select = document.querySelector('#theme');
  document.querySelector('#theme-label').textContent = labels.theme;
  const themes = {dark: labels.dark, light: labels.light, system: labels.auto};
  for (const [theme, label] of Object.entries(themes)) {
    const option = element('option', label);
    option.value = theme;
    select.append(option);
  }
  const previous = saved('theme', config.theme);
  select.value = Object.hasOwn(themes, previous) ? previous : config.theme;
  document.documentElement.dataset.theme = select.value;
  select.addEventListener('change', () => {
    document.documentElement.dataset.theme = select.value;
    save('theme', select.value);
  });
}

function setupClock() {
  const date = document.querySelector('#date');
  const clock = document.querySelector('#clock');
  const dateFormat = new Intl.DateTimeFormat(language, {dateStyle: 'full'});
  const timeFormat = new Intl.DateTimeFormat(language, {hour: '2-digit', minute: '2-digit', second: '2-digit'});
  function tick() {
    const now = new Date();
    date.textContent = dateFormat.format(now);
    clock.textContent = timeFormat.format(now);
  }
  tick();
  setInterval(tick, 1000);
}

async function boot() {
  const config = await request('/api/config');
  language = config.language;
  labels = strings[language];
  document.documentElement.lang = language;
  document.title = config.title;
  document.querySelector('#title').textContent = config.title;
  setupTheme(config);
  setupClock();

  const metrics = new Map();
  for (const widget of config.widgets) {
    const card = element('section', undefined, 'card');
    const heading = element('h2', labels[widget]);
    heading.id = `heading-${widget}`;
    card.setAttribute('aria-labelledby', heading.id);
    const body = element('div');
    card.append(heading, body);
    grid.append(card);
    if (widget === 'links') renderLinks(body, config.links);
    else if (widget === 'notes') renderNotes(body);
    else if (widget === 'tasks') renderTasks(body);
    else metrics.set(widget, body);
  }

  if (!config.widgets.length) report('empty', labels.empty);
  if (!metrics.size) return;
  async function refresh() {
    try {
      const values = await request('/api/metrics');
      for (const [widget, body] of metrics) renderMetric(widget, body, values[widget]);
      report('metrics');
    } catch {
      report('metrics', labels.refreshError);
    } finally {
      setTimeout(refresh, config.refreshSeconds * 1000);
    }
  }
  refresh();
}

boot().catch(() => report('load', labels.loadError));
