import { invoke } from '@tauri-apps/api/core';
import { useState } from 'react';
import { type Run } from './dashboard';
import { bytes } from './i18n';
import type { Language } from './types';

interface Item {path: string; bytes: number}
interface Report {
  root: string; scanned: number; skipped: number; truncated: boolean; duplicateCoverageLimited: boolean;
  folders: Item[]; largest: Item[]; duplicates: string[][];
}

export function FolderAnalysis({lang, run}: {lang: Language; run: Run}) {
  const [report, setReport] = useState<Report>();
  const [busy, setBusy] = useState(false);
  const es = lang === 'es';
  function scan() {
    void run(async () => {
      setBusy(true);
      try {
        const value = await invoke<Report | null>('scan_folder');
        if (value) setReport(value);
      } finally { setBusy(false); }
    });
  }
  return <section className="card files-card">
    <h2>{es ? 'Análisis de carpetas' : 'Folder analysis'}</h2>
    <button disabled={busy} onClick={scan}>{busy ? es ? 'Analizando…' : 'Scanning…' : es ? 'Elegir carpeta' : 'Choose folder'}</button>
    {report && <>
      <p className="detail">{report.root} · {report.scanned.toLocaleString(lang)} {es ? 'entradas' : 'entries'} · {report.skipped.toLocaleString(lang)} {es ? 'omitidas' : 'skipped'}</p>
      {(report.truncated || report.duplicateCoverageLimited) && <p className="warning">{es ? 'Se alcanzó un límite del análisis.' : 'The scan reached a processing limit.'}</p>}
      <details open><summary>{es ? 'Carpetas que más ocupan' : 'Largest folders'}</summary><SizeList items={report.folders} lang={lang}/></details>
      <details><summary>{es ? 'Archivos más grandes' : 'Largest files'}</summary><SizeList items={report.largest} lang={lang}/></details>
      <details><summary>{es ? 'Duplicados (64 KiB o más)' : 'Duplicates (64 KiB or larger)'}</summary>
        {report.duplicates.length ? <ol>{report.duplicates.map((paths, index) => <li key={index}><ul>{paths.map(path => <li key={path}>{path}</li>)}</ul></li>)}</ol>
          : <p className="detail">{es ? 'Sin coincidencias en el análisis' : 'No matches in the scan'}</p>}
      </details>
    </>}
  </section>;
}

function SizeList({items, lang}: {items: Item[]; lang: Language}) {
  return items.length ? <ul>{items.map(item => <li key={item.path}><span>{item.path}</span><strong>{bytes(item.bytes, lang)}</strong></li>)}</ul>
    : <p className="detail">{lang === 'es' ? 'Sin resultados' : 'No results'}</p>;
}

export function Backup({lang, run}: {lang: Language; run: Run}) {
  const [destination, setDestination] = useState('');
  const [busy, setBusy] = useState(false);
  const es = lang === 'es';
  function start(folder: boolean) {
    void run(async () => {
      setBusy(true);
      try {
        const result = await invoke<string | null>('create_backup', {folder, es});
        if (result) setDestination(result);
      } finally { setBusy(false); }
    });
  }
  return <section className="card">
    <h2>{es ? 'Crear copia comprimida' : 'Create compressed backup'}</h2>
    <div className="shortcuts">
      <button disabled={busy} onClick={() => start(false)}>{es ? 'Elegir archivo' : 'Choose file'}</button>
      <button disabled={busy} onClick={() => start(true)}>{es ? 'Elegir carpeta' : 'Choose folder'}</button>
    </div>
    {busy && <p role="status">{es ? 'Copia en curso…' : 'Backup in progress…'}</p>}
    {destination && <p role="status">{es ? 'Copia guardada en' : 'Backup saved to'} {destination}</p>}
  </section>;
}
