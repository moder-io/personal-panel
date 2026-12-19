import { Center } from './center';
import { invoke } from '@tauri-apps/api/core';
import { Command, Menu, X } from 'lucide-react';
import { createRoot } from 'react-dom/client';
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from 'react';
import { Dashboard, type MetricSample, type Run } from './dashboard';
import { icons } from './icons';
import { names } from './i18n';
import { Settings } from './settings';
import { Processes, SystemData, type SystemDataValue } from './system';
import type { Bootstrap, Config, Page, Process, Profile, Snapshot, StartupIssues } from './types';
import { Backup, FolderAnalysis } from './files';
import '@fontsource-variable/bricolage-grotesque';
import '@fontsource-variable/dm-sans';
import './style.css';

const groups: {es: string; en: string; pages: Page[]}[] = [
  {es: 'Equipo', en: 'Computer', pages: ['dashboard', 'center', 'hardware', 'processes', 'storage', 'network', 'energy', 'peripherals']},
  {es: 'Escritorio', en: 'Desktop', pages: ['displays', 'sound', 'applications', 'services', 'desktop', 'security']},
  {es: 'Herramientas', en: 'Tools', pages: ['terminal', 'backups', 'diagnostics', 'settings']},
];

function Clock({lang}: {lang: Config['language']}) {
  const [clock, setClock] = useState(() => new Date());
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    function tick() {
      clearTimeout(timer);
      if (document.hidden) return;
      const now = new Date();
      setClock(now);
      timer = setTimeout(tick, 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds()));
    }
    document.addEventListener('visibilitychange', tick);
    tick();
    return () => {
      clearTimeout(timer);
      document.removeEventListener('visibilitychange', tick);
    };
  }, []);
  return <div className="calendar">
    <time id="date" dateTime={clock.toISOString()}>{clock.toLocaleDateString(lang, {dateStyle: 'full'})}</time>
    <time id="clock" dateTime={clock.toISOString()}>{clock.toLocaleTimeString(lang, {hour: '2-digit', minute: '2-digit'})}</time>
  </div>;
}

const Terminal = lazy(() => import('./terminal').then(module => ({default: module.Terminal})));

function usePoll<T>(command: string | null, seconds: number, onError: (message: string) => void, revision = 0, onSample?: (value: T) => void) {
  const [data, setData] = useState<T>();
  useEffect(() => {
    if (!command) return;
    let active = true;
    let timer: ReturnType<typeof setTimeout>;
    let busy = false;
    async function refresh() {
      if (!active || !command || busy || document.hidden) return;
      clearTimeout(timer);
      busy = true;
      try {
        const value = await invoke<T | null>(command);
        if (active && value !== null) {
          setData(value);
          onSample?.(value);
        }
      } catch (error) {
        if (active) onError(String(error));
      } finally {
        busy = false;
        if (active && !document.hidden) timer = setTimeout(refresh, seconds * 1000);
      }
    }
    function onVisibility() {
      if (document.hidden) clearTimeout(timer);
      else void refresh();
    }
    document.addEventListener('visibilitychange', onVisibility);
    void refresh();
    return () => {
      active = false;
      clearTimeout(timer);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  }, [command, seconds, onError, revision, onSample]);
  return data;
}

function App() {
  const [base, setBase] = useState<Config>();
  const [profile, setProfile] = useState<Profile>();
  const [issues, setIssues] = useState<StartupIssues>();
  const [page, setPage] = useState<Page>('dashboard');
  const [menuOpen, setMenuOpen] = useState(false);
  const menuButton = useRef<HTMLButtonElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const [error, setError] = useState('');
  const [section, setSection] = useState<SystemDataValue | null>(null);
  const [revision, setRevision] = useState(0);
  const [terminalVisited, setTerminalVisited] = useState(false);
  const profileRef = useRef<Profile>(null);
  const persisted = useRef<Profile>(null);
  const pending = useRef(Promise.resolve());

  const config = profile?.config ?? base;
  const lang = config?.language ?? 'es';
  const es = lang === 'es';
  const labels = names(lang);
  const interval = config?.refreshSeconds ?? 5;
  const [history, setHistory] = useState<MetricSample[]>([]);
  const recordMetrics = useCallback((snapshot: Snapshot) => {
    const sample = {time: Date.now(), cpu: snapshot.cpu, memory: snapshot.memory?.percent};
    setHistory(current => [...current.slice(-29), sample]);
  }, []);
  const dashboard = usePoll<Snapshot>(
    config && page === 'dashboard' ? 'dashboard' : null, interval, setError, 0, recordMetrics
  );
  const hardware = usePoll<SystemDataValue>(config && page === 'hardware' ? 'hardware' : null, Math.max(2, interval), setError, revision);
  const processes = usePoll<Process[]>(config && page === 'processes' ? 'processes' : null, Math.max(2, interval), setError);
  const seenAlerts = useRef(new Set<string>());

  useEffect(() => {
    void invoke<Bootstrap>('profile').then(value => {
      setBase(value.config);
      setProfile(value.profile);
      setIssues(value.issues);
      profileRef.current = value.profile;
      persisted.current = value.profile;
    }).catch(error => setError(String(error)));
  }, []);

  useEffect(() => {
    if (!config) return;
    document.documentElement.lang = config.language;
    document.documentElement.dataset.theme = config.theme;
    document.documentElement.style.setProperty('--accent', config.accent);
  }, [config]);

  useEffect(() => {
    if (!dashboard?.alerts || !profile?.notifications) return;
    const current = new Set(dashboard.alerts);
    for (const key of current) if (!seenAlerts.current.has(key)) {
      void invoke('native_notification', {key, es}).catch(error => setError(String(error)));
    }
    seenAlerts.current = current;
  }, [dashboard?.alerts, profile?.notifications, es]);

  useEffect(() => {
    if (page === 'dashboard' || page === 'hardware' || page === 'processes' || page === 'settings' || page === 'terminal' || page === 'center' || page === 'backups') return;
    let active = true;
    const request = invoke<SystemDataValue>('system_module', {section: page});
    void request.then(data => { if (active) setSection(data); }).catch(error => {
      if (active) setError(String(error));
    });
    return () => { active = false; };
  }, [page, revision]);

  const update = useCallback((change: Partial<Profile>) => {
    if (!profileRef.current) return;
    const value = {...profileRef.current, ...change};
    profileRef.current = value;
    if (change.config === undefined) {
      setProfile({...value, config: persisted.current?.config ?? null});
    }
    pending.current = pending.current.then(async () => {
      const saved = await invoke<Profile>('save_profile', {value: {...persisted.current, ...change}});
      persisted.current = saved;
      if (profileRef.current === value) {
        profileRef.current = saved;
        setProfile(saved);
      }
    }).catch(error => {
      setError(String(error));
      if (profileRef.current === value) {
        profileRef.current = persisted.current;
        if (persisted.current) setProfile(persisted.current);
      }
    });
  }, []);

  const run: Run = useCallback(async action => {
    setError('');
    try {
      await pending.current;
      await action();
    } catch (error) {
      setError(String(error));
    }
  }, []);

  function navigate(next: Page) {
    setMenuOpen(false);
    heading.current?.focus({preventScroll: true});
    if (next === page) return;
    window.scrollTo(0, 0);
    setSection(null);
    setError('');
    if (next === 'terminal') setTerminalVisited(true);
    setPage(next);
  }

  if (!profile || !config) return <main className="boot-screen">
    <span className="brand-icon"><Command aria-hidden="true"/></span>
    <h1>Personal Panel</h1><p role="status">{error || 'Cargando…'}</p>
  </main>;

  return <div className="app-shell">
    <aside className="sidebar" onKeyDown={event => {
      if (event.key === 'Escape' && menuOpen) {
        setMenuOpen(false);
        menuButton.current?.focus();
      }
    }}>
      <div className="sidebar-header">
        <button className="brand" onClick={() => navigate('dashboard')}>
          <span className="brand-icon"><Command aria-hidden="true"/></span>Personal Panel
        </button>
        <button className="menu-toggle" ref={menuButton} aria-controls="app-navigation" aria-expanded={menuOpen}
          aria-label={menuOpen ? (es ? 'Cerrar menú' : 'Close menu') : (es ? 'Abrir menú' : 'Open menu')}
          onClick={() => setMenuOpen(open => !open)}>
          {menuOpen ? <X aria-hidden="true"/> : <Menu aria-hidden="true"/>}
        </button>
      </div>
      <nav id="app-navigation" aria-label={es ? 'Módulos' : 'Modules'} className="navigation" data-open={menuOpen}>
        {groups.map(group => <div key={group.en} className="nav-group">
          <h2>{es ? group.es : group.en}</h2>
          {group.pages.map(item => {
            const Icon = icons[item];
            return <button key={item} aria-current={page === item ? 'page' : undefined} onClick={() => navigate(item)}>
              <Icon size={17} aria-hidden="true"/><span>{labels[item]}</span>
            </button>;
          })}
        </div>)}
      </nav>
    </aside>
    <main>
      <div className="topbar">
        <label className="theme-control">{es ? 'Tema' : 'Theme'} <select disabled={Boolean(issues?.profile)} value={config.theme} onChange={event => update({config: {...config, theme: event.target.value as Config['theme']}})}>
          <option value="dark">{es ? 'Oscuro' : 'Dark'}</option><option value="light">{es ? 'Claro' : 'Light'}</option>
          <option value="system">{es ? 'Del sistema' : 'System'}</option>
        </select></label>
      </div>
      <header className={page === 'dashboard' ? 'masthead dashboard-hero' : 'masthead'}>
        <h1 ref={heading} tabIndex={-1}>{page === 'dashboard' ? config.title : labels[page]}</h1>
        {page === 'dashboard' && <>
          <div className="hero-art" aria-hidden="true"><span/><span/><span/></div>
          <Clock lang={lang}/>
        </>}
      </header>
      {issues?.config && <div role="alert" className="error-box startup-issue">
        <p>{es ? 'Se usan los ajustes de fábrica como base. Corrige el archivo y vuelve a abrir Personal Panel.' : 'Factory settings are used as the base. Fix the file and reopen Personal Panel.'}</p>
        <p className="detail">{issues.config}</p>
      </div>}
      {issues?.profile && <div role="alert" className="error-box startup-issue">
        <p>{es ? 'El perfil está en modo de solo lectura. Repara el JSON o mueve el archivo a una ubicación segura y vuelve a abrir Personal Panel.' : 'The profile is read-only. Repair the JSON or move the file to a safe location and reopen Personal Panel.'}</p>
        <p className="detail">{issues.profile}</p>
      </div>}
      {error && <div role="alert" className="error-box"><span>{error}</span><button onClick={() => setError('')}>{es ? 'Cerrar' : 'Dismiss'}</button></div>}
      {page !== 'terminal' && <div key={page} className="page-content">
        {page === 'dashboard' ? <Dashboard config={config} profile={profile} data={dashboard ?? {}} history={history} readOnly={Boolean(issues?.profile)} save={update} run={run}/>
          : page === 'processes' ? <Processes data={processes ?? []} lang={lang} run={run}/>
          : page === 'settings' ? <Settings key={JSON.stringify(config)} config={config} profile={profile} readOnly={Boolean(issues?.profile)} update={update} run={run}/>
          : page === 'center' ? <Center es={es} navigate={navigate}/>
          : page === 'backups' ? <Backup lang={lang} run={run}/>
          : <SystemData section={page} data={page === 'hardware' ? hardware ?? section : section} lang={lang} run={run} refresh={() => {setRevision(value => value + 1);}}/>}
        {page === 'storage' && <FolderAnalysis lang={lang} run={run}/>}
      </div>}
      {terminalVisited && <div className={page === 'terminal' ? 'page-content' : undefined} hidden={page !== 'terminal'}>
        <Suspense fallback={<p role="status">{es ? 'Cargando terminal…' : 'Loading terminal…'}</p>}>
          <Terminal active={page === 'terminal'} lang={lang} theme={config.theme} run={run}/>
        </Suspense>
      </div>}
    </main>
  </div>;
}

createRoot(document.getElementById('root')!).render(<App/>);
