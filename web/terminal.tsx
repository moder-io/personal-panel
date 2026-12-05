import { Channel, invoke } from '@tauri-apps/api/core';
import { FitAddon } from '@xterm/addon-fit';
import { Terminal as XTerm } from '@xterm/xterm';
import { useEffect, useRef, useState } from 'react';
import { type Run } from './dashboard';
import type { Language, Theme } from './types';
import '@xterm/xterm/css/xterm.css';

interface Tab { id: number; shell: string }
interface Appearance { size: number; font: string; foreground: string; background: string }
const fonts = ['monospace', 'DejaVu Sans Mono', 'Liberation Mono', 'JetBrains Mono'];
const initial: Appearance = {size: 14, font: 'monospace', foreground: '', background: ''};

function TerminalView({tab, active, es, appearance, run}: {tab: Tab; active: boolean; es: boolean; appearance: Appearance; run: Run}) {
  const host = useRef<HTMLDivElement>(null);
  const terminal = useRef<XTerm>(null);
  const [ended, setEnded] = useState(false);
  const [failure, setFailure] = useState('');

  useEffect(() => {
    if (!host.current) return;
    let disposed = false;
    let id: number | undefined;
    let input = Promise.resolve();
    const view = new XTerm({allowProposedApi: false, scrollback: 5000, convertEol: false, cursorBlink: true});
    terminal.current = view;
    const fit = new FitAddon();
    view.loadAddon(fit);
    view.open(host.current);
    const channel = new Channel<string | null>(data => {
      if (disposed) return;
      if (data === null) {
        id = undefined;
        setEnded(true);
      } else {
        const bytes = Uint8Array.from(atob(data), byte => byte.charCodeAt(0));
        view.write(bytes);
      }
    });
    function updateSize() {
      if (!host.current?.clientWidth || !host.current?.clientHeight) return;
      fit.fit();
      if (id !== undefined) void invoke('terminal_resize', {id, cols: Math.min(500, view.cols), rows: Math.min(300, view.rows)}).catch(() => undefined);
    }
    const observer = new ResizeObserver(updateSize);
    observer.observe(host.current);
    const subscription = view.onData(data => {
      if (id === undefined) return;
      const session = id;
      input = input.then(() => invoke<void>('terminal_input', {id: session, data})).catch(error => {
        if (!disposed && id !== undefined) setFailure(String(error));
      });
    });
    fit.fit();
    void invoke<number>('terminal_open', {shell: tab.shell, cols: Math.min(500, Math.max(2, view.cols)), rows: Math.min(300, Math.max(2, view.rows)), channel})
      .then(value => {
        if (disposed) void invoke('terminal_close', {id: value}).catch(() => undefined);
        else { id = value; updateSize(); }
      }).catch(error => { if (!disposed) setFailure(String(error)); });
    return () => {
      disposed = true;
      observer.disconnect();
      subscription.dispose();
      if (id !== undefined) void invoke('terminal_close', {id}).catch(() => undefined);
      view.dispose();
      terminal.current = null;
    };
  }, [tab.shell]);

  const {size, font, foreground, background} = appearance;
  useEffect(() => {
    if (!terminal.current) return;
    terminal.current.options.fontSize = size;
    terminal.current.options.fontFamily = font;
    terminal.current.options.theme = {
      foreground, background, cursor: foreground,
    };
    if (active) terminal.current.focus();
  }, [active, size, font, foreground, background]);

  return <section className="card terminal-card" hidden={!active}>
    <div className="shortcuts">
      <button onClick={() => void run(async () => {
        const text = terminal.current?.getSelection();
        if (text) await invoke('terminal_copy', {text});
      })}>{es ? 'Copiar selección' : 'Copy selection'}</button>
      <button disabled={ended} onClick={() => void run(async () => {
        const text = await invoke<string>('terminal_paste');
        terminal.current?.paste(text);
        terminal.current?.focus();
      })}>{es ? 'Pegar' : 'Paste'}</button>
    </div>
    <div className="terminal-screen" ref={host}/>
    {failure && <p role="alert">{failure}</p>}
    {ended && <p role="status">{es ? 'La sesión terminó.' : 'The session ended.'}</p>}
  </section>;
}

export function Terminal({active, lang, theme, run}: {active: boolean; lang: Language; theme: Theme; run: Run}) {
  const [shells, setShells] = useState<string[]>([]);
  const [shell, setShell] = useState('');
  const [tabs, setTabs] = useState<Tab[]>([]);
  const [current, setCurrent] = useState(0);
  const [appearance, setAppearance] = useState(initial);
  const [systemLight, setSystemLight] = useState(() => matchMedia('(prefers-color-scheme: light)').matches);
  const light = theme === 'light' || (theme === 'system' && systemLight);
  const foreground = appearance.foreground || (light ? '#241d39' : '#f5f2ff');
  const background = appearance.background || (light ? '#f8f6fc' : '#141420');

  useEffect(() => {
    const query = matchMedia('(prefers-color-scheme: light)');
    const onChange = (event: MediaQueryListEvent) => setSystemLight(event.matches);
    query.addEventListener('change', onChange);
    return () => query.removeEventListener('change', onChange);
  }, []);
  const next = useRef(0);
  const es = lang === 'es';
  useEffect(() => {
    void run(async () => {
      const installed = await invoke<string[]>('terminal_shells');
      setShells(installed);
      setShell(installed[0] ?? '');
    });
  }, [run]);

  function close(id: number) {
    const rest = tabs.filter(tab => tab.id !== id);
    setTabs(rest);
    if (current === id) setCurrent(rest.at(-1)?.id ?? 0);
  }
  return <div hidden={!active}>
    <div className="section-controls">
      <label>{es ? 'Intérprete' : 'Shell'} <select value={shell} onChange={event => setShell(event.target.value)}>{shells.map(name => <option key={name}>{name}</option>)}</select></label>
      <button disabled={!shell || tabs.length >= 12} onClick={() => {
        const id = ++next.current;
        setTabs([...tabs, {id, shell}]);
        setCurrent(id);
      }}>{es ? 'Nueva pestaña' : 'New tab'}</button>
      <label>{es ? 'Fuente' : 'Font'} <select value={appearance.font} onChange={event => setAppearance({...appearance, font: event.target.value})}>{fonts.map(font => <option key={font}>{font}</option>)}</select></label>
      <label>{es ? 'Tamaño' : 'Size'} <select value={appearance.size} onChange={event => setAppearance({...appearance, size: Number(event.target.value)})}>{[11, 12, 14, 16, 18, 20].map(size => <option key={size}>{size}</option>)}</select></label>
      <label>{es ? 'Texto' : 'Text'} <input type="color" value={foreground} onChange={event => setAppearance({...appearance, foreground: event.target.value})}/></label>
      <label>{es ? 'Fondo' : 'Background'} <input type="color" value={background} onChange={event => setAppearance({...appearance, background: event.target.value})}/></label>
    </div>
    <div className="terminal-tabs">{tabs.map(tab => <div key={tab.id}>
      <button aria-pressed={tab.id === current} onClick={() => setCurrent(tab.id)}>{tab.shell} {tab.id}</button>
      <button aria-label={`${es ? 'Cerrar pestaña' : 'Close tab'} ${tab.id}`} onClick={() => close(tab.id)}>×</button>
    </div>)}</div>
    {tabs.map(tab => <TerminalView key={tab.id} tab={tab} active={active && current === tab.id} es={es} appearance={{...appearance, foreground, background}} run={run}/>)}
  </div>;
}
