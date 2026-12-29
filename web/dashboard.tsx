import { invoke } from '@tauri-apps/api/core';
import { useState, type CSSProperties, type FormEvent, type ReactNode } from 'react';
import { icons } from './icons';
import { bytes, names, percent } from './i18n';
import type { Config, Language, Profile, Snapshot, Widget } from './types';

export type Run = (action: () => Promise<unknown>) => Promise<void>;
type Save = (change: Partial<Profile>) => void;

function Gauge({value, label, lang, children}: {value?: number | null; label: string; lang: Language; children?: ReactNode}) {
  if (value == null) return <><p className="detail">{lang === 'es' ? 'Sin datos' : 'Unavailable'}</p>{children}</>;
  return <><div className="number">{percent(value, lang)}</div><div className="meter"><progress value={value} max={100} aria-label={label}/><span aria-hidden="true" style={{width: `${Math.min(100, Math.max(0, value))}%`}}/></div>{children}</>;
}

function Tasks({profile, save, lang, readOnly}: {profile: Profile; save: Save; lang: Language; readOnly: boolean}) {
  const [text, setText] = useState('');
  const [due, setDue] = useState('');
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState('all');
  const [starsOnly, setStarsOnly] = useState(false);
  const [edit, setEdit] = useState<{index: number; text: string; due: string}>();
  const es = lang === 'es';
  const t = (spanish: string, english: string) => es ? spanish : english;
  const now = new Date();
  const today = [now.getFullYear(), String(now.getMonth() + 1).padStart(2, '0'), String(now.getDate()).padStart(2, '0')].join('-');
  const dateFormat = new Intl.DateTimeFormat(lang, {dateStyle: 'medium', timeZone: 'UTC'});
  const dateProps = {type: 'date', min: '0001-01-01', max: '9999-12-31', 'aria-label': t('Fecha límite', 'Due date')};
  const full = profile.tasks.length >= 1000;
  const completed = profile.tasks.filter(task => task.done).length;
  const search = query.trim().toLocaleLowerCase(lang);
  const visible = profile.tasks.map((task, index) => ({task, index})).filter(({task}) => {
    if (starsOnly && !task.starred) return false;
    if (!task.text.toLocaleLowerCase(lang).includes(search)) return false;
    switch (filter) {
      case 'open': return !task.done;
      case 'done': return task.done;
      case 'today': return !task.done && task.due === today;
      case 'overdue': return !task.done && task.due && task.due < today;
      case 'undated': return !task.done && !task.due;
      default: return true;
    }
  }).sort((a, b) => Number(!!b.task.starred) - Number(!!a.task.starred));

  function add(event: FormEvent) {
    event.preventDefault();
    if (!text.trim() || full) return;
    save({tasks: [...profile.tasks, {text: text.trim(), done: false, due: due || undefined}]});
    setText('');
    setDue('');
    setStarsOnly(false);
    setFilter('all');
    setQuery('');
  }

  return <>
    <form className="task-controls" onSubmit={add}>
      <input type="text" required maxLength={200} disabled={readOnly || full} aria-label={t('Nueva tarea', 'New task')}
        placeholder={t('Nueva tarea', 'New task')} value={text} onChange={event => setText(event.target.value)} />
      <input {...dateProps} disabled={readOnly || full} value={due} onChange={event => setDue(event.target.value)}/>
      <button disabled={readOnly || full}>{t('Añadir', 'Add')}</button>
    </form>
    {full && <p className="detail">{t('Límite de 1.000 tareas alcanzado.', 'The 1,000-task limit has been reached.')}</p>}
    {profile.tasks.length > 0 && <>
      <p className="detail">{t(`${completed} de ${profile.tasks.length} completadas`, `${completed} of ${profile.tasks.length} completed`)}</p>
      <div className="task-controls">
        <input type="search" aria-label={t('Buscar tareas', 'Search tasks')} placeholder={t('Buscar tareas', 'Search tasks')}
          value={query} onChange={event => { setEdit(undefined); setQuery(event.target.value); }}/>
        <select aria-label={t('Filtrar tareas', 'Filter tasks')} value={filter}
          onChange={event => { setEdit(undefined); setFilter(event.target.value); }}>
          <option value="all">{t('Todas', 'All')}</option>
          <option value="open">{t('Pendientes', 'Pending')}</option>
          <option value="today">{t('Vencen hoy', 'Due today')}</option>
          <option value="overdue">{t('Atrasadas', 'Overdue')}</option>
          <option value="undated">{t('Pendientes sin fecha', 'Pending without date')}</option>
          <option value="done">{t('Completadas', 'Completed')}</option>
        </select>
        <button aria-pressed={starsOnly} onClick={() => { setEdit(undefined); setStarsOnly(!starsOnly); }}>
          ★ {t('Destacadas', 'Starred')}
        </button>
      </div>
    </>}
    {visible.length === 0 && <p className="detail">{profile.tasks.length
      ? t('No hay tareas que coincidan.', 'No matching tasks.')
      : t('Sin tareas', 'No tasks')}</p>}
    <ul className="task-list">{visible.map(({task, index}) => <li key={index}>
      {edit?.index === index ? <form className="task-controls task-edit" onSubmit={event => {
        event.preventDefault();
        if (!edit.text.trim()) return;
        save({tasks: profile.tasks.map((value, position) => position === index ? {...value, text: edit.text.trim(), due: edit.due || undefined} : value)});
        setEdit(undefined);
      }}>
        <input autoFocus type="text" required maxLength={Math.max(200, task.text.length)} aria-label={t('Texto de la tarea', 'Task text')}
          value={edit.text} onChange={event => setEdit({...edit, text: event.target.value})}/>
        <input {...dateProps} value={edit.due} onChange={event => setEdit({...edit, due: event.target.value})}/>
        <button>{t('Guardar', 'Save')}</button>
        <button type="button" onClick={() => setEdit(undefined)}>{t('Cancelar', 'Cancel')}</button>
      </form> : <>
        <label>
          <input type="checkbox" checked={task.done} disabled={readOnly} onChange={event =>
            save({tasks: profile.tasks.map((value, position) => position === index ? {...value, done: event.target.checked} : value)})}/>
          <span>{task.text}
            {task.due && <time dateTime={task.due}>
              {!task.done && task.due < today && <strong>{t('Atrasada', 'Overdue')} · </strong>}
              {!task.done && task.due === today && <strong>{t('Hoy', 'Today')} · </strong>}
              {dateFormat.format(new Date(task.due))}
            </time>}
          </span>
        </label>
        <div className="task-actions">
          <button disabled={readOnly} aria-pressed={!!task.starred} aria-label={`${t('Destacar', 'Star')} · ${task.text}`}
            onClick={() => save({tasks: profile.tasks.map((value, position) =>
              position === index ? {...value, starred: !value.starred} : value)})}>
            {task.starred ? '★' : '☆'}
          </button>
          <button disabled={readOnly} aria-label={`${t('Editar', 'Edit')} · ${task.text}`} onClick={() => setEdit({index, text: task.text, due: task.due ?? ''})}>{t('Editar', 'Edit')}</button>
          <button disabled={readOnly} aria-label={`${t('Eliminar', 'Delete')} · ${task.text}`} onClick={() => {
            setEdit(undefined);
            save({tasks: profile.tasks.filter((_, position) => index !== position)});
          }}>{t('Eliminar', 'Delete')}</button>
        </div>
      </>}
    </li>)}</ul>
  </>;
}

export interface MetricSample {
  time: number;
  cpu?: number | null;
  memory?: number | null;
}

function MetricHistory({samples, metric, lang}: {samples: MetricSample[]; metric: 'cpu' | 'memory'; lang: Language}) {
  const values = samples.flatMap(sample => sample[metric] ?? []);
  if (!values.length) return null;
  const es = lang === 'es';
  const time = new Intl.DateTimeFormat(lang, {hour: '2-digit', minute: '2-digit', second: '2-digit'});
  return <figure className="metric-history">
    <figcaption className="detail">{es ? 'Historial de la sesión' : 'Session history'}</figcaption>
    <div className="metric-bars" aria-hidden="true">
      {samples.map((sample, index) => {
        const value = sample[metric];
        return <span key={index} title={`${time.format(sample.time)} · ${value == null ? '—' : percent(value, lang)}`}
          style={{height: value == null ? 0 : `max(2px, ${Math.min(100, Math.max(0, value))}%)`}}/>;
      })}
    </div>
    <div className="detail metric-range">
      <span>{time.format(samples[0].time)} – {time.format(samples[samples.length - 1].time)}</span>
      <span>{es ? 'Pico' : 'Peak'} {percent(Math.max(...values), lang)}</span>
    </div>
  </figure>;
}

function duration(seconds: number | null | undefined, lang: Language) {
  if (seconds == null) return '—';
  const units = [[86400, 'day'], [3600, 'hour'], [60, 'minute']] as const;
  return units.flatMap(([scale, unit]) => {
    const count = Math.floor((seconds ?? 0) / scale);
    seconds = (seconds ?? 0) % scale;
    return count || scale === 60 ? new Intl.NumberFormat(lang, {style: 'unit', unit, unitDisplay: 'narrow'}).format(count) : [];
  }).join(' ');
}

export function Dashboard({config, profile, data, history, readOnly, save, run}: {config: Config; profile: Profile; data: Snapshot; history: MetricSample[]; readOnly: boolean; save: Save; run: Run}) {
  const lang = config.language;
  const es = lang === 'es';
  const labels = names(lang);
  const empty = (message = es ? 'Sin datos' : 'Unavailable') => <p className="detail">{message}</p>;
  const resource = (usage: Snapshot['memory'], label: string) => <Gauge value={usage?.percent} label={label} lang={lang}>
    {usage && <p className="detail">{bytes(usage.used, lang)} / {bytes(usage.total, lang)}</p>}
  </Gauge>;
  function body(widget: Widget): ReactNode {
    switch (widget) {
      case 'cpu': return <>
        <Gauge value={data.cpu} label={labels.cpu} lang={lang}/>
        <MetricHistory samples={history} metric="cpu" lang={lang}/>
      </>;
      case 'memory': return <>
        {resource(data.memory, labels.memory)}
        <MetricHistory samples={history} metric="memory" lang={lang}/>
      </>;
      case 'swap': return resource(data.swap, labels.swap);
      case 'gpu': return data.gpu?.length ? data.gpu.map(gpu => <div key={gpu.card}><h3>{gpu.card} · {gpu.driver ?? gpu.vendor ?? '—'}</h3>
        <Gauge value={gpu.percent} label={gpu.card} lang={lang}>{gpu.memoryTotal != null && <p className="detail">{bytes(gpu.memoryUsed, lang)} / {bytes(gpu.memoryTotal, lang)}</p>}</Gauge></div>) : empty();
      case 'disk': return data.disk?.length ? data.disk.map((disk, index) => <div key={index}><h3>{disk.path}</h3>{resource(disk.usage, disk.path)}</div>) : empty();
      case 'system': return <dl>{[
        [es ? 'Equipo' : 'Host', data.system?.hostname], [es ? 'Distribución' : 'Distribution', data.system?.distro],
        ['Kernel', data.system?.kernel], [labels.desktop, data.system?.desktop], [es ? 'Sesión' : 'Session', data.system?.session],
        [es ? 'En marcha' : 'Uptime', duration(data.system?.uptime, lang)],
      ].map(([label, value]) => <Definition key={label} label={label ?? ''} value={value ?? '—'}/>)}</dl>;
      case 'battery': return data.battery?.length ? data.battery.map(battery => <div key={battery.name}>
        <h3>{battery.name}</h3><Gauge value={battery.percent} label={battery.name} lang={lang}><p className="detail">{battery.status}</p></Gauge>
      </div>) : empty(data.battery && (es ? 'Batería no detectada' : 'No battery detected') || undefined);
      case 'network': return <dl>
        <Definition label={es ? 'Bajada' : 'Download'} value={bytes(data.network?.download, lang, true)}/>
        <Definition label={es ? 'Subida' : 'Upload'} value={bytes(data.network?.upload, lang, true)}/>
      </dl>;
      case 'sensors': {
        const readings = data.sensors?.filter(sensor => sensor.unit === '°C');
        return readings?.length ? <dl className="sensor-list">{readings.map((sensor, index) => <Definition key={index}
          label={`${sensor.device} · ${sensor.sensor}`} value={`${sensor.value.toLocaleString(lang, {maximumFractionDigits: 1})} °C`}/>)}</dl> : empty();
      }
      case 'alerts': return data.alerts?.length ? data.alerts.map(alert => <p key={alert} className="warning">{alert === 'memoryHigh'
        ? es ? 'Memoria por encima del 90 %' : 'Memory above 90%'
        : es ? 'Batería baja' : 'Battery is low'}</p>) : empty(data.alerts && (es ? 'Sin alertas' : 'No alerts') || undefined);
      case 'actions': return <div className="shortcuts">{[
        ['lock', es ? 'Bloquear' : 'Lock'], ['suspend', es ? 'Suspender' : 'Suspend'],
        ['restart', es ? 'Reiniciar' : 'Restart'], ['powerOff', es ? 'Apagar' : 'Shut down'],
      ].map(([action, label]) => <button key={action} onClick={() => void run(() => invoke('power_action', {action, es}))}>{label}</button>)}</div>;
      case 'links': {
        const groups = new Map<string, number[]>();
        config.links.forEach((link, index) => groups.set(link.group, [...(groups.get(link.group) ?? []), index]));
        return groups.size ? Array.from(groups, ([group, indexes]) => <div key={group}>{group && <h3>{group}</h3>}
          <div className="shortcuts">{indexes.map(index => <button key={index} onClick={() => void run(() => invoke('open_link', {index}))}>{config.links[index].name}</button>)}</div>
        </div>) : empty(es ? 'Sin accesos configurados' : 'No links configured');
      }
      case 'notes': return <textarea readOnly={readOnly} value={profile.notes} maxLength={65000} aria-label={labels.notes} placeholder={es ? 'Escribe una nota…' : 'Write a note…'} onChange={event => save({notes: event.target.value})}/>;
      case 'tasks': return <Tasks profile={profile} save={save} lang={lang} readOnly={readOnly}/>;
    }
  }
  return <div className="grid dashboard-grid">{config.widgets.map((widget, index) => {
    const Icon = icons[widget];
    return <section key={widget} className="card widget" data-widget={widget} style={{'--step': Math.min(index, 9)} as CSSProperties} aria-labelledby={`heading-${widget}`}>
      <h2 id={`heading-${widget}`}><span className="widget-icon"><Icon size={18} aria-hidden="true"/></span>{labels[widget]}</h2>
      {body(widget)}
    </section>;
  })}</div>;
}

export function Definition({label, value}: {label: string; value: ReactNode}) {
  return <><dt>{label}</dt><dd>{value}</dd></>;
}
