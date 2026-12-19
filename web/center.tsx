import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { RefreshCw, ShieldCheck, HardDrive, History, Wrench } from 'lucide-react';
import { names } from './i18n';
import type { Page } from './types';

const tools = {
  dev: ['Dev Center', 'Dev Center'],
  verify: ['Verificar copias locales', 'Verify local backups'],
  snapshots: ['Listar instantáneas', 'List snapshots'],
  audit: ['Verificar todo el repositorio', 'Check all repository data'],
  restore: ['Restaurar última en carpeta nueva', 'Restore latest to a new folder'],
  containers: ['Espacio de Podman', 'Podman usage'],
  system: ['Diagnóstico local', 'Local diagnostics'],
  update: ['Actualizar DNF y Flatpak', 'Update DNF and Flatpak'],
};
type Tool = keyof typeof tools;
type Overview = Record<'system' | 'user' | 'timer' | 'snapshot' | 'history' | 'packages' | 'storage', string | null>
  & {tools: Tool[]; copies: string[]};
const pages: Page[] = ['services','applications','storage','security','backups','diagnostics','desktop'];

export function Center({es, navigate}: {es: boolean; navigate: (page: Page) => void}) {
  const [data, setData] = useState<Overview>();
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(true);
  const t = (a: string, b: string) => es ? a : b;
  const labels = names(es ? 'es' : 'en');
  const unknown = t('Sin datos', 'No data');
  async function load() {
    setBusy(true);
    setError('');
    try { setData(await invoke<Overview>('overview')); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void load(); }, []);
  const actions = (keys: Tool[]) => <div className="center-actions">
    {keys.filter(key => data?.tools.includes(key)).map(tool =>
      <button key={tool} onClick={() => {
        setError('');
        invoke('launch_tool', {tool, es}).catch(e => setError(String(e)));
      }}>{tools[tool][es ? 0 : 1]}</button>)}
  </div>;
  const failures = (value: string | null) => value === '' ? t('Sin fallos', 'No failures') : value ?? unknown;
  return <section className="control-center">
    <div className="center-actions">
      <button onClick={load} disabled={busy}><RefreshCw size={15}/>{busy ? t('Consultando…','Loading…') : t('Actualizar vista','Refresh')}</button>
      {pages.map(page => <button key={page} onClick={() => navigate(page)}>{labels[page]}</button>)}
    </div>
    {error && <p role="alert" className="error-box">{error}</p>}
    {data && <div className="center-grid">
      <article>
        <h2><Wrench/>{t('Estado del equipo','System status')}</h2>
        <strong>{t('Servicios del sistema','System units')}</strong>
        <pre>{failures(data.system)}</pre>
        <strong>{t('Sesión de usuario','User session')}</strong>
        <pre>{failures(data.user)}</pre>
        {actions(['dev','system','update'])}
      </article>
      <article>
        <h2><HardDrive/>{t('Espacio en disco','Disk usage')}</h2>
        <pre>{data.storage || unknown}</pre>
        {actions(['containers'])}
      </article>
      <article>
        <h2><ShieldCheck/>{t('Copias del entorno','Environment backups')}</h2>
        <strong>{t('Última copia local detectada','Latest local archive found')}</strong>
        <pre>{data.copies[0] ?? unknown}</pre>
        <strong>{t('Última instantánea según el registro','Last snapshot in the log')}</strong>
        <pre>{data.snapshot ? new Date(data.snapshot).toLocaleString(es ? 'es' : 'en') : unknown}</pre>
        <p>{t('El registro no confirma la integridad del disco. Las consultas externas pueden montarlo.', 'The log does not verify disk integrity. External checks may mount the disk.')}</p>
        <details><summary>{t('Programación y archivos locales','Schedule and local files')}</summary>
          <pre>{data.timer || unknown}</pre><pre>{data.copies.join('\n') || unknown}</pre>
        </details>
        {actions(['verify','snapshots','audit','restore'])}
      </article>
      <article>
        <h2><History/>{t('Actividad reciente','Recent activity')}</h2>
        <details open><summary>{t('Servicio de copias','Backup service')}</summary><pre>{data.history || unknown}</pre></details>
        <details><summary>{t('Últimos RPM instalados','Recent RPM installs')}</summary><pre>{data.packages || unknown}</pre></details>
      </article>
    </div>}
  </section>;
}
