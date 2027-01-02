import { invoke } from '@tauri-apps/api/core';
import { useState } from 'react';
import { type Run } from './dashboard';
import { bytes } from './i18n';
import type { Language } from './types';

interface Item {path: string; bytes: number}
interface Report {
  root: string; scanned: number; skipped: number; truncated: boolean; duplicateCoverageLimited: boolean;
  fileCount: number; totalBytes: number; duplicateGroups: number; duplicateBytes: number;
  duplicateGroupBytes: number[];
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
      <div role="status">
        <p><bdi>{report.root}</bdi></p>
        <dl className="scan-summary">
          <div><dt>{es ? 'Archivos contabilizados' : 'Files counted'}</dt><dd>{report.fileCount.toLocaleString(lang)}</dd></div>
          <div><dt>{es ? 'Tamaño total' : 'Total size'}</dt><dd>{bytes(report.totalBytes, lang)}</dd></div>
          <div><dt>{es ? 'Copias adicionales' : 'Extra copies'}</dt><dd>{bytes(report.duplicateBytes, lang)}</dd></div>
        </dl>
        <p className="detail">{report.scanned.toLocaleString(lang)} {es ? 'entradas' : 'entries'} · {report.skipped.toLocaleString(lang)} {es ? 'omitidas' : 'skipped'}</p>
        {report.truncated && <p className="warning">{es ? 'Análisis parcial. Se alcanzó el límite de entradas. Elige una subcarpeta.' : 'Partial scan. Entry limit reached. Choose a subfolder.'}</p>}
        {report.duplicateCoverageLimited && <p className="warning">{es ? 'No se pudieron comparar todos los archivos dentro del límite de 512 MiB.' : 'Some files could not be compared within the 512 MiB limit.'}</p>}
      </div>
      <details open><summary>{es ? 'Carpetas que más ocupan' : 'Largest folders'}</summary><SizeList items={report.folders} lang={lang}/></details>
      <details><summary>{es ? 'Archivos más grandes' : 'Largest files'}</summary><SizeList items={report.largest} lang={lang}/></details>
      <details><summary>{es ? 'Duplicados (64 KiB o más)' : 'Duplicates (64 KiB or larger)'} · {report.duplicateGroups.toLocaleString(lang)} {report.duplicateGroups === 1 ? es ? 'grupo' : 'group' : es ? 'grupos' : 'groups'}</summary>
        {report.duplicates.length ? <>
          <p className="detail">{es ? 'Se descuenta una copia por grupo. El espacio real en disco puede variar.' : 'One copy per group is excluded. Actual disk usage may vary.'}</p>
          {report.duplicateGroups > report.duplicates.length && <p className="warning">{es ? 'Solo se muestran los 50 grupos con más bytes repetidos.' : 'Only the 50 groups with the most duplicate bytes are shown.'}</p>}
          {report.duplicates.map((paths, index) => <details className="scan-group" key={paths[0]}>
            <summary><strong>{bytes(report.duplicateGroupBytes[index], lang)}</strong> · {paths.length} {es ? 'archivos' : 'files'} · <bdi>{paths[0].split('/').pop()}</bdi></summary>
            <ul>{paths.map(path => <li key={path}><bdi>{path}</bdi></li>)}</ul>
          </details>)}
        </> : <p className="detail">{es ? 'Sin coincidencias en el análisis' : 'No matches in the scan'}</p>}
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
