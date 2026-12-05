import { invoke } from '@tauri-apps/api/core';
import { createRoot } from 'react-dom/client';
import { lazy, Suspense, useCallback, useEffect, useRef, useState } from 'react';
import { Dashboard, type Run } from './dashboard';
import { names } from './i18n';
import { Settings } from './settings';
import { Processes, SystemData, type SystemDataValue } from './system';
import { modules, type Bootstrap, type Config, type Page, type Process, type Profile, type Snapshot } from './types';
import { Backup, FolderAnalysis } from './files';
import './style.css';

const pages: Page[] = ['dashboard', 'hardware', 'processes', ...modules, 'terminal', 'backups', 'settings'];

const Terminal = lazy(() => import('./terminal').then(module => ({default: module.Terminal})));

function usePoll<T>(command: string | null, seconds: number, onError: (message: string) => void, refresh = 0) {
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
        if (active && value !== null) setData(value);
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
  }, [command, seconds, onError, refresh]);
  return data;
}

function App() {
  const [base, setBase] = useState<Config>();
  const [profile, setProfile] = useState<Profile>();
  const [page, setPage] = useState<Page>('dashboard');
  const [clock, setClock] = useState(() => new Date());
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
  const dashboard = usePoll<Snapshot>(config && page === 'dashboard' ? 'dashboard' : null, interval, setError);
  const hardware = usePoll<SystemDataValue>(config && page === 'hardware' ? 'hardware' : null, Math.max(2, interval), setError, revision);
  const processes = usePoll<Process[]>(config && page === 'processes' ? 'processes' : null, Math.max(2, interval), setError);
  const seenAlerts = useRef(new Set<string>());

  useEffect(() => {
    void invoke<Bootstrap>('profile').then(value => {
      setBase(value.config);
      setProfile(value.profile);
      profileRef.current = value.profile;
      persisted.current = value.profile;
    }).catch(error => setError(String(error)));
    const timer = setInterval(() => { if (!document.hidden) setClock(new Date()); }, 1000);
    return () => clearInterval(timer);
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
    if (page === 'dashboard' || page === 'hardware' || page === 'processes' || page === 'settings' || page === 'terminal' || page === 'backups') return;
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
    if (!change.config) setProfile(value);
    pending.current = pending.current.then(async () => {
      await invoke('save_profile', {value});
      persisted.current = value;
      if (profileRef.current === value) setProfile(value);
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
    if (next === page) return;
    setSection(null);
    setError('');
    if (next === 'terminal') setTerminalVisited(true);
    setPage(next);
  }

  if (!profile || !config) return <main><h1>Personal Panel</h1><p role="status">{error || 'Cargando…'}</p></main>;
  return <main>
    <header className="masthead">
      <div><time id="date" dateTime={clock.toISOString()}>{clock.toLocaleDateString(lang, {dateStyle: 'full'})}</time>
        <h1>{page === 'dashboard' ? config.title : labels[page]}</h1></div>
      <div className="toolbar">
        <time id="clock" dateTime={clock.toISOString()}>{clock.toLocaleTimeString(lang)}</time>
        <label className="theme-control">{es ? 'Tema' : 'Theme'} <select value={config.theme} onChange={event => update({config: {...config, theme: event.target.value as Config['theme']}})}>
          <option value="dark">{es ? 'Oscuro' : 'Dark'}</option><option value="light">{es ? 'Claro' : 'Light'}</option>
          <option value="system">{es ? 'Del sistema' : 'System'}</option>
        </select></label>
      </div>
    </header>
    <nav aria-label={es ? 'Módulos' : 'Modules'} className="navigation">{pages.map(item =>
      <button key={item} aria-current={page === item ? 'page' : undefined} onClick={() => navigate(item)}>{labels[item]}</button>
    )}</nav>
    {error && <div role="alert" className="error-box"><span>{error}</span><button onClick={() => setError('')}>{es ? 'Cerrar' : 'Dismiss'}</button></div>}
    {page === 'dashboard' ? <Dashboard config={config} profile={profile} data={dashboard ?? {}} save={update} run={run}/>
      : page === 'processes' ? <Processes data={processes ?? []} lang={lang} run={run}/>
      : page === 'settings' ? <Settings key={JSON.stringify(config)} config={config} profile={profile} update={update} run={run}/>
      : page === 'backups' ? <Backup lang={lang} run={run}/>
      : page === 'terminal' ? null
      : <SystemData section={page} data={page === 'hardware' ? hardware ?? section : section} lang={lang} run={run} refresh={() => {setRevision(value => value + 1);}}/>}
    {page === 'storage' && <FolderAnalysis lang={lang} run={run}/>}
    {terminalVisited && <Suspense fallback={<p role="status">{es ? 'Cargando terminal…' : 'Loading terminal…'}</p>}>
      <Terminal active={page === 'terminal'} lang={lang} theme={config.theme} run={run}/>
    </Suspense>}
  </main>;
}

createRoot(document.getElementById('root')!).render(<App/>);
