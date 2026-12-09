import { invoke } from '@tauri-apps/api/core';
import { useEffect, useRef, useState, type FormEvent } from 'react';
import { names } from './i18n';
import { widgets, type Config, type Language, type Profile, type Theme, type Widget } from './types';
import type { Run } from './dashboard';

export function Settings({config, profile, readOnly, update, run}: {config: Config; profile: Profile; readOnly: boolean; update: (value: Partial<Profile>) => void; run: Run}) {
  const [draft, setDraft] = useState(config);
  const [disks, setDisks] = useState(config.disks.join('\n'));
  const [links, setLinks] = useState(() => config.links.map((link, id) => ({...link, id})));
  const nextLinkId = useRef(config.links.length);
  const [autostart, setAutostart] = useState<boolean | undefined>();
  const [autostartError, setAutostartError] = useState('');
  const [validation, setValidation] = useState('');
  const es = config.language === 'es';
  const labels = names(config.language);
  const t = (spanish: string, english: string) => es ? spanish : english;

  useEffect(() => {
    let active = true;
    invoke<boolean>('autostart_status').then(value => {
      if (active) setAutostart(value);
    }).catch(error => {
      if (active) setAutostartError(String(error));
    });
    return () => {active = false;};
  }, []);

  function field<K extends keyof Config>(key: K, value: Config[K]) {
    setDraft(current => ({...current, [key]: value}));
  }
  function move(widget: Widget, direction: -1 | 1) {
    const order = [...draft.widgets];
    const index = order.indexOf(widget);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= order.length) return;
    [order[index], order[target]] = [order[target], order[index]];
    field('widgets', order);
  }
  function save(event: FormEvent) {
    event.preventDefault();
    const diskPaths = disks.split('\n').map(path => path.trim()).filter(Boolean);
    if (diskPaths.some(path => !path.startsWith('/'))) {
      setValidation(t('Escribe una ruta absoluta por línea.', 'Enter one absolute path per line.'));
      return;
    }
    const entries = links.map(({name, url, group}) => ({name: name.trim(), url: url.trim(), group: group.trim()}));
    if (entries.some(link => !link.name || !/^https?:\/\//i.test(link.url))) {
      setValidation(t('Cada acceso necesita un nombre y una dirección HTTP o HTTPS.', 'Each link needs a name and an HTTP or HTTPS address.'));
      return;
    }
    setValidation('');
    update({config: {...draft, disks: diskPaths, links: entries}});
  }

  function editLink(id: number, field: 'name' | 'url' | 'group', value: string) {
    setLinks(current => current.map(link => link.id === id ? {...link, [field]: value} : link));
  }

  return <>
    <form className="settings-form" onSubmit={save}>
      <section className="card">
        <h2>{t('Apariencia', 'Appearance')}</h2>
        <div className="fields">
          <label>{t('Título', 'Title')} <input type="text" required value={draft.title} onChange={event => field('title', event.target.value)}/></label>
          <label>{t('Idioma', 'Language')} <select value={draft.language} onChange={event => field('language', event.target.value as Language)}>
            <option value="es">Español</option><option value="en">English</option>
          </select></label>
          <label>{t('Tema', 'Theme')} <select value={draft.theme} onChange={event => field('theme', event.target.value as Theme)}>
            <option value="dark">{t('Oscuro', 'Dark')}</option><option value="light">{t('Claro', 'Light')}</option>
            <option value="system">{t('Del sistema', 'System')}</option>
          </select></label>
          <label>{t('Color de acento', 'Accent color')} <input type="color" value={draft.accent} onChange={event => field('accent', event.target.value)}/></label>
          <label>{t('Actualización en segundos', 'Refresh interval in seconds')} <input type="number" min={1} max={300} required value={draft.refreshSeconds} onChange={event => field('refreshSeconds', event.target.valueAsNumber)}/></label>
        </div>
      </section>
      <section className="card">
        <h2>{t('Tarjetas', 'Widgets')}</h2>
        <ul className="widget-order">{[...draft.widgets, ...widgets.filter(widget => !draft.widgets.includes(widget))].map(widget => {
          const index = draft.widgets.indexOf(widget);
          return <li key={widget}>
            <label><input type="checkbox" checked={index >= 0} onChange={event => field('widgets', event.target.checked
              ? [...draft.widgets, widget] : draft.widgets.filter(item => item !== widget))}/> {labels[widget]}</label>
            {index >= 0 && <div>
              <button type="button" disabled={index === 0} onClick={() => move(widget, -1)} aria-label={`${t('Subir', 'Move up')} · ${labels[widget]}`}>↑</button>
              <button type="button" disabled={index === draft.widgets.length - 1} onClick={() => move(widget, 1)} aria-label={`${t('Bajar', 'Move down')} · ${labels[widget]}`}>↓</button>
            </div>}
          </li>;
        })}</ul>
      </section>
      <section className="card">
        <h2><label htmlFor="disk-paths">{t('Rutas de discos', 'Disk paths')}</label></h2>
        <p id="disk-paths-hint" className="detail">{t('Una ruta absoluta por línea.', 'One absolute path per line.')}</p>
        <textarea id="disk-paths" aria-describedby="disk-paths-hint" value={disks} onChange={event => setDisks(event.target.value)}/>
      </section>
      <section className="card">
        <h2>{t('Accesos rápidos', 'Quick links')}</h2>
        {links.map((link, index) => <fieldset className="link-fields" key={link.id}>
          <legend>{t('Acceso', 'Link')} {index + 1}</legend>
          <label>{t('Nombre', 'Name')} <input type="text" required value={link.name} onChange={event => editLink(link.id, 'name', event.target.value)}/></label>
          <label>URL <input type="url" required value={link.url} onChange={event => editLink(link.id, 'url', event.target.value)}/></label>
          <label>{t('Grupo (opcional)', 'Group (optional)')} <input type="text" value={link.group} onChange={event => editLink(link.id, 'group', event.target.value)}/></label>
          <button type="button" onClick={() => setLinks(current => current.filter(item => item.id !== link.id))}>{t('Eliminar acceso', 'Remove link')}</button>
        </fieldset>)}
        <button type="button" onClick={() => {
          const id = nextLinkId.current++;
          setLinks(current => [...current, {id, name: '', url: '', group: ''}]);
        }}>{t('Añadir acceso', 'Add link')}</button>
      </section>
      {validation && <p role="alert">{validation}</p>}
      <button className="save-button" disabled={readOnly}>{t('Guardar ajustes', 'Save settings')}</button>
    </form>
    <section className="card settings-desktop">
      <h2>{t('Integración con el escritorio', 'Desktop integration')}</h2>
      <div className="fields">
        <label><input type="checkbox" checked={autostart ?? false} disabled={autostart === undefined} onChange={event => {
          const enabled = event.target.checked;
          void run(async () => { await invoke('set_autostart', {enabled}); setAutostart(enabled); });
        }}/> {t('Iniciar al entrar en la sesión', 'Start on sign-in')}</label>
        {autostartError && <p className="detail">{autostartError}</p>}
        <label><input type="checkbox" disabled={readOnly} checked={!profile.hideTray} onChange={event => update({hideTray: !event.target.checked})}/> {t('Mostrar en la bandeja', 'Show in system tray')}</label>
        <label><input type="checkbox" disabled={readOnly} checked={profile.notifications} onChange={event => update({notifications: event.target.checked})}/> {t('Activar notificaciones', 'Enable notifications')}</label>
      </div>
      <div className="shortcuts">
        <button disabled={!profile.notifications} onClick={() => void run(() => invoke('native_notification', {key: 'test', es}))}>{t('Probar notificación', 'Test notification')}</button>
        <button disabled={readOnly} onClick={() => void run(async () => {
          const result = await invoke<Profile | null>('transfer_profile', {export: false, es});
          if (result) update(result);
        })}>{t('Importar perfil', 'Import profile')}</button>
        <button disabled={readOnly} onClick={() => void run(() => invoke('transfer_profile', {export: true, es}))}>{t('Exportar perfil', 'Export profile')}</button>
      </div>
    </section>
  </>;
}
