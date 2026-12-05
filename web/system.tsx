import { invoke } from '@tauri-apps/api/core';
import { useMemo, useState } from 'react';
import { bytes, percent } from './i18n';
import type { Language, Process, Signal, SystemModule } from './types';
import { Definition, type Run } from './dashboard';

type Sort = 'pid' | 'name' | 'cpu' | 'ram' | 'readRate' | 'writeRate';
const fields: Sort[] = ['pid', 'name', 'cpu', 'ram', 'readRate', 'writeRate'];

function orderedTree(rows: Process[]) {
  const members = new Set(rows.map(row => row.pid));
  const groups = new Map<number, Process[]>();
  for (const row of rows) {
    const parent = members.has(row.parent) && row.parent !== row.pid ? row.parent : 0;
    const siblings = groups.get(parent) ?? [];
    siblings.push(row);
    groups.set(parent, siblings);
  }
  const visited = new Set<number>();
  const result: {row: Process; depth: number}[] = [];
  function visit(row: Process, depth: number) {
    if (visited.has(row.pid)) return;
    visited.add(row.pid);
    result.push({row, depth});
    if (depth < 32) groups.get(row.pid)?.forEach(child => visit(child, depth + 1));
  }
  groups.get(0)?.forEach(row => visit(row, 0));
  rows.forEach(row => visit(row, 0));
  return result;
}

export function Processes({data, lang, run}: {data: Process[]; lang: Language; run: Run}) {
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState('all');
  const [tree, setTree] = useState(false);
  const [sort, setSort] = useState<{field: Sort; ascending: boolean}>({field: 'cpu', ascending: false});
  const [selected, setSelected] = useState('');
  const es = lang === 'es';
  const labels = ['PID', es ? 'Proceso' : 'Process', 'CPU', 'RAM', es ? 'Lectura' : 'Read', es ? 'Escritura' : 'Write'];
  const identity = (row: Process) => `${row.pid}:${row.start}`;
  const detail = data.find(row => identity(row) === selected);
  const rows = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    const filtered = data.filter(row => (!search || row.name.toLocaleLowerCase().includes(search) || String(row.pid).includes(search)) &&
      (filter === 'all' || (filter === 'mine' && row.actionable) || (filter === 'paused' && ['T', 't'].includes(row.state))));
    filtered.sort((a, b) => {
      const field = sort.field;
      if (field === 'name') return a.name.localeCompare(b.name) * (sort.ascending ? 1 : -1);
      const left = a[field], right = b[field];
      if (left == null) return right == null ? 0 : 1;
      if (right == null) return -1;
      return (left - right) * (sort.ascending ? 1 : -1);
    });
    return tree ? orderedTree(filtered) : filtered.map(row => ({row, depth: 0}));
  }, [data, query, filter, sort, tree]);

  function signal(row: Process, action: Signal) {
    return run(() => invoke('process_signal', {pid: row.pid, start: row.start, signal: action, es}));
  }
  return <section className="card">
    <div className="section-controls">
      <input type="text" value={query} onChange={event => setQuery(event.target.value)} aria-label={es ? 'Buscar procesos' : 'Find processes'} placeholder={es ? 'Nombre o PID' : 'Name or PID'}/>
      <select value={filter} onChange={event => setFilter(event.target.value)} aria-label={es ? 'Filtrar procesos' : 'Filter processes'}>
        <option value="all">{es ? 'Todos' : 'All'}</option><option value="mine">{es ? 'Gestionables' : 'Manageable'}</option>
        <option value="paused">{es ? 'Pausados' : 'Paused'}</option>
      </select>
      <label><input type="checkbox" checked={tree} onChange={event => setTree(event.target.checked)}/> {es ? 'Árbol' : 'Tree'}</label>
    </div>
    {selected && <div className="process-detail">
      {detail ? <><h2>{detail.name} · {detail.pid}</h2><dl>
        <Definition label={es ? 'Proceso padre' : 'Parent process'} value={detail.parent}/>
        <Definition label={es ? 'Estado' : 'State'} value={detail.state}/>
        <Definition label="UID" value={detail.uid}/>
        <Definition label={es ? 'Prioridad' : 'Nice'} value={detail.nice}/>
        <Definition label={es ? 'Afinidad de CPU' : 'CPU affinity'} value={detail.affinity ?? '—'}/>
      </dl>
      {detail.actionable && <div className="shortcuts">
        {['T', 't'].includes(detail.state) ? <button onClick={() => void signal(detail, 'resume')}>{es ? 'Reanudar' : 'Resume'}</button>
          : <button onClick={() => void signal(detail, 'pause')}>{es ? 'Pausar' : 'Pause'}</button>}
        <button onClick={() => void signal(detail, 'terminate')}>{es ? 'Finalizar' : 'Terminate'}</button>
      </div>}</> : <p>{es ? 'El proceso ya no está disponible.' : 'The process is no longer available.'}</p>}
      <button onClick={() => setSelected('')}>{es ? 'Cerrar detalles' : 'Close details'}</button>
    </div>}
    <div className="table-scroll"><table><thead><tr>{fields.map((field, index) => <th key={field}
      aria-sort={sort.field === field ? sort.ascending ? 'ascending' : 'descending' : 'none'}>
      <button className="table-button" onClick={() => setSort({field, ascending: sort.field === field ? !sort.ascending : field === 'name' || field === 'pid'})}>{labels[index]} {sort.field === field ? sort.ascending ? '↑' : '↓' : ''}</button>
    </th>)}</tr></thead><tbody>
      {rows.map(({row, depth}) => <tr key={identity(row)}>
        <td>{row.pid}</td><td><button className="table-button" style={{paddingInlineStart: `${Math.min(depth, 12) * 0.8}em`}} onClick={() => setSelected(identity(row))}>{depth > 0 && '↳ '}{row.name}</button></td>
        <td>{percent(row.cpu, lang)}</td><td>{bytes(row.ram, lang)}</td>
        <td>{bytes(row.readRate, lang, true)}</td><td>{bytes(row.writeRate, lang, true)}</td>
      </tr>)}
    </tbody></table></div>
    {rows.length === 0 && <p className="detail">{es ? 'Sin resultados' : 'No results'}</p>}
  </section>;
}

type Data = string | number | boolean | null | Data[] | {[key: string]: Data};
function isObject(value: Data): value is Record<string, Data> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function DataView({data, lang}: {data: Data; lang: Language}) {
  const es = lang === 'es';
  if (data == null) return <span className="detail">—</span>;
  if (Array.isArray(data)) {
    if (!data.length) return <p className="detail">{es ? 'Sin datos' : 'No data'}</p>;
    if (data.every(isObject)) {
      const keys = Array.from(new Set(data.flatMap(row => Object.keys(row))));
      return <div className="table-scroll"><table><thead><tr>{keys.map(key => <th key={key}>{key}</th>)}</tr></thead>
        <tbody>{data.map((row, index) => <tr key={index}>{keys.map(key => <td key={key}><DataView data={row[key] ?? null} lang={lang}/></td>)}</tr>)}</tbody>
      </table></div>;
    }
    return <ul>{data.map((value, index) => <li key={index}><DataView data={value} lang={lang}/></li>)}</ul>;
  }
  if (isObject(data)) {
    if (typeof data.status === 'string' && typeof data.detail === 'string') {
      if (data.status === 'available') {
        return data.detail ? <pre>{data.detail}</pre> : <p className="detail">{es ? 'Sin resultados' : 'No results'}</p>;
      }
      return <p role="status" className="detail">{data.status === 'unavailable'
        ? es ? 'Dependencia no disponible' : 'Dependency unavailable'
        : es ? 'No se pudo consultar' : 'Query failed'} · {String(data.detail || data.code || '—')}</p>;
    }
    return <dl>{Object.entries(data).map(([key, value]) => <Definition key={key} label={key} value={<DataView data={value} lang={lang}/>}/>)}</dl>;
  }
  return <>{String(data)}</>;
}

const sectionTitles: Record<string, [string, string]> = {
  model: ['Modelo de CPU', 'CPU model'], board: ['Placa base y firmware', 'Mainboard and firmware'],
  cpu: ['Núcleos', 'CPU cores'], gpu: ['GPU', 'GPU'], sensors: ['Sensores', 'Sensors'], pci: ['Dispositivos PCI', 'PCI devices'],
  usb: ['Dispositivos USB', 'USB devices'], block: ['Discos y particiones', 'Disks and partitions'],
  interfaces: ['Interfaces e IP', 'Interfaces and IP addresses'], connections: ['Conexiones activas', 'Active connections'],
  monitors: ['Monitores', 'Monitors'], desktopMonitors: ['Pantallas detectadas', 'Detected displays'],
  diskRates: ['Actividad de disco (B/s)', 'Disk activity (B/s)'], smart: ['Salud SMART (ATA)', 'SMART health (ATA)'],
  routes: ['Rutas IPv4', 'IPv4 routes'], dns: ['Resolución DNS local', 'Local DNS configuration'], system: ['Servicios del sistema', 'System services'], user: ['Servicios del usuario', 'User services'],
  timers: ['Temporizadores', 'Timers'], boot: ['Tiempo de arranque', 'Boot time'], profiles: ['Perfiles', 'Profiles'],
  battery: ['Batería', 'Battery'], desktopEntries: ['Aplicaciones instaladas', 'Installed applications'],
  firewall: ['Firewall', 'Firewall'], sessions: ['Sesiones', 'Sessions'], secureBoot: ['Arranque seguro', 'Secure Boot'],
  errors: ['Errores del arranque actual', 'Current boot errors'], kernel: ['Registros del kernel', 'Kernel logs'],
  failedServices: ['Servicios fallidos', 'Failed services'], printers: ['Impresoras', 'Printers'], scanners: ['Escáneres', 'Scanners'],
};

type Apply = (input: Record<string, unknown>, refresh?: boolean) => void;

function BlockDevices({raw, lang, apply}: {raw: Data; lang: Language; apply: Apply}) {
  if (!isObject(raw) || raw.status !== 'available' || typeof raw.detail !== 'string') return <DataView data={raw} lang={lang}/>;
  try {
    const view = JSON.parse(raw.detail) as {blockdevices: Record<string, Data>[]};
    function flatten(rows: Record<string, Data>[], scope = ''): Record<string, Data>[] {
      return rows.flatMap(({children, mountpoints, ...row}) => [
        {...row, name: scope + String(row.name), mountpoints: Array.isArray(mountpoints) ? mountpoints.filter(Boolean).join(', ') : mountpoints},
        ...Array.isArray(children) ? flatten(children.filter(isObject), `${scope}↳ `) : [],
      ]);
    }
    const es = lang === 'es';
    const rows = flatten(view.blockdevices);
    return <div className="table-scroll"><table><thead><tr>
      {(es ? ['Unidad', 'Tamaño', 'Formato', 'Montaje', 'Acciones'] : ['Device', 'Size', 'Format', 'Mount', 'Actions']).map(label => <th key={label}>{label}</th>)}
    </tr></thead><tbody>{rows.map((row, index) => {
      const device = String(row.name).replace(/^(↳ )+/, '');
      const mount = String(row.mountpoints ?? '').split(', ')[0];
      const disk = !!row.fstype && !['swap', 'crypto_LUKS', 'LVM2_member'].includes(String(row.fstype));
      return <tr key={index}><td>{String(row.name)}</td><td>{String(row.size ?? '—')}</td><td>{String(row.fstype ?? '—')}</td><td>{mount || '—'}</td>
        <td><div className="shortcuts">
          {mount.startsWith('/') && <button onClick={() => apply({operation: 'browseMount', path: mount}, false)}>{es ? 'Explorar' : 'Browse'}</button>}
          {disk && mount !== '/' && !['/boot', '/boot/efi', '/usr', '/var', '/home'].includes(mount) &&
            <button onClick={() => apply({operation: mount ? 'unmount' : 'mount', device})}>{mount ? es ? 'Desmontar' : 'Unmount' : es ? 'Montar' : 'Mount'}</button>}
        </div></td>
      </tr>;
    })}</tbody></table></div>;
  } catch {
    return <DataView data={raw} lang={lang}/>;
  }
}

function successfulText(data: Data | undefined) {
  return data != null && isObject(data) && data.status === 'available' && typeof data.detail === 'string' ? data.detail : null;
}

function Services({raw, lang, apply, scope}: {raw: Data; lang: Language; apply: Apply; scope: 'user' | 'system'}) {
  const [query, setQuery] = useState('');
  const es = lang === 'es';
  const lines = successfulText(raw);
  if (!lines) return <DataView data={raw} lang={lang}/>;
  const units = lines.split('\n').map(line => line.trim().replace(/^●\s*/, '').split(/\s+/)).filter(cells => cells[0]?.endsWith('.service'));
  const verbs = [['start', 'Iniciar', 'Start'], ['stop', 'Detener', 'Stop'], ['restart', 'Reiniciar', 'Restart'], ['enable', 'Habilitar', 'Enable'], ['disable', 'Deshabilitar', 'Disable']];
  return <>
    <input type="text" aria-label={es ? 'Buscar servicio' : 'Find service'} value={query} onChange={event => setQuery(event.target.value)} />
    <div className="table-scroll"><table><thead><tr><th>{es ? 'Unidad' : 'Unit'}</th><th>{es ? 'Estado' : 'State'}</th><th>{es ? 'Acciones' : 'Actions'}</th></tr></thead>
      <tbody>{units.filter(([unit]) => unit.toLowerCase().includes(query.toLowerCase())).map(([unit, , active, sub]) => <tr key={unit}>
        <td>{unit}</td><td>{active} / {sub}</td><td><div className="shortcuts">
          {verbs.map(([action, spanish, english]) => <button key={action} onClick={() => apply({operation: 'service', unit, scope, action})}>{es ? spanish : english}</button>)}
        </div></td>
      </tr>)}</tbody>
    </table></div>
  </>;
}

function Applications({raw, lang, apply}: {raw: Data; lang: Language; apply: Apply}) {
  const [query, setQuery] = useState('');
  const es = lang === 'es';
  if (!isObject(raw)) return <DataView data={raw} lang={lang}/>;
  const apps = Object.entries(raw).filter(([id, label]) => `${label} ${id}`.toLowerCase().includes(query.toLowerCase()))
    .sort((left, right) => String(left[1]).localeCompare(String(right[1]), lang));
  return <>
    <input type="text" aria-label={es ? 'Buscar aplicación' : 'Find application'} value={query} onChange={event => setQuery(event.target.value)} />
    <div className="table-scroll"><ul>{apps.map(([id, label]) => <li key={id}><span>{String(label)}</span>
      <button onClick={() => apply({operation: 'launchApplication', id}, false)}>{es ? 'Abrir' : 'Open'}</button>
    </li>)}</ul></div>
  </>;
}

function Connections({raw, lang, apply}: {raw: Data; lang: Language; apply: Apply}) {
  const text = successfulText(raw);
  const es = lang === 'es';
  if (!text) return <DataView data={raw} lang={lang}/>;
  return <ul>{text.split('\n').map(line => {
    const [uuid, type, ...name] = line.split(':');
    return <li key={uuid}><span>{name.join(':').replace(/\\(:|\\)/g, '$1')} · {type}</span>
      <div className="shortcuts">
        <button onClick={() => apply({operation: 'networkProfile', uuid, active: true})}>{es ? 'Conectar' : 'Connect'}</button>
        <button onClick={() => apply({operation: 'networkProfile', uuid, active: false})}>{es ? 'Desconectar' : 'Disconnect'}</button>
      </div>
    </li>;
  })}</ul>;
}

function Audio({data, lang, apply}: {data: SystemDataValue; lang: Language; apply: Apply}) {
  const es = lang === 'es';
  return <section className="card">
    <h2>{es ? 'Dispositivos predeterminados' : 'Default devices'}</h2>
    {[false, true].map(microphone => {
      const key = microphone ? 'inputVolume' : 'outputVolume';
      const text = successfulText(data[key]);
      const match = text?.match(/Volume:\s+([0-9.]+)/);
      const volume = match ? Math.round(Number(match[1]) * 100) : null;
      const muted = text?.includes('[MUTED]');
      const label = microphone ? es ? 'Micrófono' : 'Microphone' : es ? 'Salida' : 'Output';
      return <div key={key} className="section-controls"><label>{label} {volume == null ? '—' : `${volume}%`}{' '}
        <input aria-label={label} type="range" min="0" max="100" disabled={volume == null} defaultValue={Math.min(100, volume ?? 0)}
          key={`${key}:${volume}`} onPointerUp={event => apply({operation: 'volume', percent: event.currentTarget.valueAsNumber, microphone})}
          onKeyUp={event => { if (['ArrowLeft', 'ArrowRight', 'ArrowDown', 'ArrowUp', 'Home', 'End', 'PageUp', 'PageDown'].includes(event.key)) apply({operation: 'volume', percent: event.currentTarget.valueAsNumber, microphone}); }}/>
      </label><button disabled={volume == null} onClick={() => apply({operation: 'mute', muted: !muted, microphone})}>
        {muted ? es ? 'Activar sonido' : 'Unmute' : es ? 'Silenciar' : 'Mute'}
      </button></div>;
    })}
    {successfulText(data.pipewire) && <form onSubmit={event => {
      event.preventDefault();
      const id = Number(new FormData(event.currentTarget).get('id'));
      apply({operation: 'audioDefault', id});
    }}><input name="id" type="number" min="1" max="4294967295" required aria-label={es ? 'ID del dispositivo PipeWire' : 'PipeWire device ID'}/><button>{es ? 'Elegir por ID' : 'Set default by ID'}</button></form>}
  </section>;
}

const settingsPages: Partial<Record<SystemModule, [string, string, string][]>> = {
  displays: [['display', 'Configurar pantallas', 'Configure displays'], ['nightLight', 'Luz nocturna', 'Night light']],
  sound: [['sound', 'Mezclador de Plasma', 'Plasma mixer']],
  network: [['network', 'Configurar conexiones', 'Configure connections'], ['bluetooth', 'Gestionar Bluetooth', 'Manage Bluetooth']],
  applications: [['defaultApps', 'Aplicaciones predeterminadas', 'Default applications']],
  services: [['autostart', 'Aplicaciones al inicio', 'Startup applications']],
  desktop: [['wallpaper', 'Fondo de pantalla', 'Wallpaper'], ['theme', 'Tema de Plasma', 'Plasma theme'],
    ['icons', 'Iconos', 'Icons'], ['fonts', 'Fuentes', 'Fonts'], ['cursor', 'Cursor', 'Cursor'],
    ['shortcuts', 'Atajos', 'Shortcuts'], ['windows', 'Ventanas', 'Windows'], ['effects', 'Efectos', 'Effects']],
  energy: [['energy', 'Ajustes de energía', 'Power settings']],
  security: [['users', 'Gestionar usuarios', 'Manage users']],
  peripherals: [['printers', 'Impresoras', 'Printers'], ['bluetooth', 'Bluetooth', 'Bluetooth'],
    ['keyboard', 'Teclado', 'Keyboard'], ['mouse', 'Ratón', 'Mouse']],
};

export function SystemData({data, lang, section, refresh, run}: {data: SystemDataValue | null; lang: Language; section: SystemModule | 'hardware'; refresh: () => void; run: Run}) {
  const es = lang === 'es';
  const apply: Apply = (input, reload = true) => {
    void run(async () => {
      await invoke('control', {input, es});
      if (reload) refresh();
    });
  };
  return <>
    <div className="section-controls">
      <button onClick={refresh}>{es ? 'Actualizar' : 'Refresh'}</button>
      {section === 'diagnostics' && <button onClick={() => void run(() => invoke('export_diagnostics'))}>{es ? 'Exportar informe' : 'Export report'}</button>}
      {section === 'network' && successfulText(data?.networkManager) && [true, false].map(enabled => <button key={String(enabled)} onClick={() => apply({operation: 'wifi', enabled})}>
        {enabled ? es ? 'Activar Wi-Fi' : 'Enable Wi-Fi' : es ? 'Desactivar Wi-Fi' : 'Disable Wi-Fi'}
      </button>)}
    </div>
    {data?.kdeSettings === true && section !== 'hardware' && settingsPages[section] &&
      <div className="card native-settings"><h2>{es ? 'Preferencias de KDE Plasma' : 'KDE Plasma settings'}</h2>
        <div className="shortcuts">{settingsPages[section]?.map(([page, spanish, english]) =>
          <button key={page} onClick={() => apply({operation: 'desktopSettings', page}, false)}>{es ? spanish : english}</button>
        )}</div>
      </div>}
    {!data ? <p role="status">{es ? 'Consultando el sistema…' : 'Reading system data…'}</p> :
      <div className="system-grid">
        {section === 'sound' && <Audio data={data} lang={lang} apply={apply}/>}
        {Object.entries(data).filter(([key]) => key !== "kdeSettings").map(([key, value]) => {
          if (section === 'sound' && ['outputVolume', 'inputVolume'].includes(key) && successfulText(value)) return null;
          return <section key={key} className="card">
            <h2>{key === 'profiles' && section === 'network' ? es ? 'Conexiones guardadas' : 'Saved connections' : sectionTitles[key]?.[es ? 0 : 1] ?? key}</h2>
            {section === 'storage' && key === 'block' ? <BlockDevices raw={value} lang={lang} apply={apply}/>
              : section === 'services' && (key === 'user' || key === 'system') ? <Services raw={value} lang={lang} apply={apply} scope={key}/>
              : section === 'applications' && key === 'desktopEntries' ? <Applications raw={value} lang={lang} apply={apply}/>
              : section === 'network' && key === 'profiles' ? <Connections raw={value} lang={lang} apply={apply}/>
              : <DataView data={value} lang={lang}/>}
            {section === 'energy' && key === 'profiles' && <div className="shortcuts">{[
              ['powerSaver', 'power-saver', 'Ahorro', 'Power saver'], ['balanced', 'balanced', 'Equilibrado', 'Balanced'], ['performance', 'performance', 'Rendimiento', 'Performance'],
            ].filter(([, token]) => successfulText(value)?.includes(`${token}:`)).map(([profile, , spanish, english]) =>
              <button key={profile} onClick={() => apply({operation: 'powerProfile', profile})}>{es ? spanish : english}</button>
            )}</div>}
          </section>;
        })}
      </div>}
  </>;
}

export type SystemDataValue = Record<string, Data>;
