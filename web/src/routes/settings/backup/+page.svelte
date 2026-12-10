<!-- 08.9 Backup & updates: daily backups on the server, download a zip, purge photos, app version + update check. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiError, get, patch, post, type Health } from '#lib/api/client.js';
	import { Badge, Button, Icon, toast } from '#lib/components/index.js';
	import { formatClock, formatDate, isoDate } from '#lib/format.js';
	import { i18n, t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import PurgePhotos from '#lib/settings/PurgePhotos.svelte';
	import SettingsTitle from '#lib/settings/SettingsTitle.svelte';
	import Toggle from '#lib/settings/Toggle.svelte';
	import { compareVersions, formatBytes } from '#lib/settings/logic.js';
	import type { Backup, BusinessSettings } from '#lib/settings/types.js';

	const RELEASES = 'https://api.github.com/repos/donnyridwan/Haily/releases/latest';
	const UPDATE_CMD = 'docker compose pull && docker compose up -d';

	let backups = $state<Backup[] | null>(null);
	let photos = $state<{ files: number; bytes: number } | null>(null);
	let loadError = $state<string | null>(null);
	let creating = $state(false);
	let withPhotos = $state(false);
	let autoCheck = $state(true);
	let version = $state(session.pub?.version ?? '');

	type Release = { tag_name: string; name: string | null; body: string | null; html_url: string };
	let release = $state<Release | null>(null);
	let check = $state<'idle' | 'checking' | 'none' | 'failed' | 'done'>('idle');
	const newer = $derived(!!release && !!version && compareVersions(release.tag_name, version) > 0);

	async function load() {
		loadError = null;
		try {
			const [list, biz] = await Promise.all([get<{ rows: Backup[]; photos: { files: number; bytes: number } }>('/settings/backups'), get<BusinessSettings>('/settings/business')]);
			backups = list.rows;
			photos = list.photos;
			autoCheck = biz.update_check;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	onMount(() => {
		load().then(() => {
			if (autoCheck) checkUpdate();
		});
		if (!version) get<Health>('/health').then((h) => (version = h.version)).catch(() => {});
	});

	function when(at: string): string {
		return `${formatDate(isoDate(new Date(at), session.tz))} ${formatClock(at, session.tz)}`;
	}
	function kind(name: string): string {
		if (name.startsWith('daily-')) return t('settings.backup.kind_daily');
		if (name.startsWith('manual-')) return t('settings.backup.kind_manual');
		return t('settings.backup.kind_migration');
	}

	async function backupNow() {
		creating = true;
		try {
			await post('/settings/backups');
			toast.show(t('settings.backup.created'));
			await load();
		} catch (err) {
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		} finally {
			creating = false;
		}
	}
	function download() {
		window.location.href = `/api/v1/settings/backups/download${withPhotos ? '?photos=true' : ''}`;
	}

	async function checkUpdate() {
		check = 'checking';
		try {
			const res = await fetch(RELEASES, { headers: { Accept: 'application/vnd.github+json' }, credentials: 'omit' });
			if (res.status === 404) {
				release = null;
				check = 'none';
				return;
			}
			if (!res.ok) throw new Error(String(res.status));
			release = (await res.json()) as Release;
			check = 'done';
		} catch {
			check = 'failed';
		}
	}
	async function setAutoCheck(v: boolean) {
		try {
			await patch('/settings/business', { update_check: v });
			if (v && check === 'idle') checkUpdate();
		} catch (err) {
			autoCheck = !v;
			toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
		}
	}
	async function copyCmd() {
		try {
			await navigator.clipboard.writeText(UPDATE_CMD);
			toast.show(t('common.copied'));
		} catch {
			toast.show(tError('unknown'), 'error');
		}
	}
</script>

<SettingsTitle title={t('settings.nav.backup')} subtitle={t('settings.backup.subtitle')} />

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !backups}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<section class="s-card">
		<div class="s-card-head"><Icon name="database" size={16} /><h2>{t('settings.backup.data_title')}</h2></div>
		<div class="s-row wrap">
			<span class="s-row-text">
				<span class="s-row-title">{t('settings.backup.daily')}</span>
				<span class="s-row-desc">
					{#if backups.length}
						{t('settings.backup.daily_last', { when: when(backups[0].created_at), size: formatBytes(backups[0].size, i18n.locale), n: backups.length })}
					{:else}
						{t('settings.backup.daily_none')}
					{/if}
				</span>
			</span>
			<Badge tone="green" label={t('status.active')} />
		</div>
		<div class="s-row wrap btn-row">
			<span class="s-row-text">
				<span class="s-row-title">{t('settings.backup.now')}</span>
				<span class="s-row-desc">{t('settings.backup.now_text')}</span>
			</span>
			<Button variant="secondary" size="md" icon="refresh" disabled={creating} onclick={backupNow}>{t('settings.backup.now')}</Button>
		</div>
		<div class="s-row wrap btn-row">
			<span class="s-row-text">
				<span class="s-row-title">{t('settings.backup.download')}</span>
				<span class="s-row-desc">{t('settings.backup.download_text')}</span>
				<label class="check small"><input type="checkbox" bind:checked={withPhotos} />{t('settings.backup.with_photos')}</label>
			</span>
			<Button variant="secondary" size="md" icon="download" onclick={download}>{t('settings.backup.download')}</Button>
		</div>
		{#if backups.length}
			<details class="list">
				<summary>{t('settings.backup.list_title', { n: backups.length })}</summary>
				<ul>
					{#each backups as b (b.name)}
						<li><span class="spacer">{kind(b.name)}</span><span class="mono">{when(b.created_at)}</span><span class="mono size">{formatBytes(b.size, i18n.locale)}</span><Button variant="ghost" size="sm" icon="download" href="/api/v1/settings/backups/download?name={encodeURIComponent(b.name)}" aria-label={t('settings.backup.download_one', { name: kind(b.name) })} /></li>
					{/each}
				</ul>
			</details>
		{/if}
	</section>

	<section class="s-card">
		<div class="s-card-head"><Icon name="camera" size={16} /><h2>{t('settings.backup.photos_title')}</h2></div>
		<div class="s-row wrap btn-row">
			<span class="s-row-text"><span class="s-row-desc">{t('settings.backup.photos_text')}</span>{#if photos}<span class="s-row-desc">{t('settings.backup.photos_usage', { n: photos.files, size: formatBytes(photos.bytes, i18n.locale) })}</span>{/if}</span>
			<PurgePhotos />
		</div>
	</section>

	<section class="s-card">
		<div class="s-card-head"><Icon name="refresh" size={16} /><h2>{t('settings.backup.version_title')}</h2></div>
		<div class="ver">
			<div class="ver-row">
				<span class="muted">{t('settings.backup.installed')}</span>
				<span class="mono strong">{version ? `v${version.replace(/^v/, '')}` : '–'}</span>
				<span class="spacer"></span>
				{#if check === 'checking'}
					<span class="hint">{t('settings.backup.checking')}</span>
				{:else if check === 'done' && release}
					{#if newer}
						<Badge tone="blue" label={t('settings.backup.available', { v: release.tag_name.replace(/^v/, '') })} />
					{:else}
						<Badge tone="green" label={t('settings.backup.up_to_date')} />
					{/if}
				{:else if check === 'none'}
					<span class="hint">{t('settings.backup.no_releases')}</span>
				{:else if check === 'failed'}
					<span class="hint">{t('settings.backup.check_failed')}</span>
				{/if}
				<Button variant="secondary" icon="refresh" disabled={check === 'checking'} onclick={checkUpdate}>{t('settings.backup.check')}</Button>
			</div>
			{#if newer && release}
				<div class="s-note">
					<Icon name="info" size={15} />
					<span class="notes">
						<span class="medium">{release.name || release.tag_name}</span>
						{#if release.body}<span class="body">{release.body}</span>{/if}
						<a href={release.html_url} target="_blank" rel="noopener noreferrer">{t('settings.backup.open_release')}</a>
					</span>
				</div>
			{/if}
			<div class="field">
				<span class="label">{t('settings.backup.update_how')}</span>
				<span class="help">{t('settings.backup.update_text')}</span>
				<div class="cmd">
					<code>{UPDATE_CMD}</code>
					<Button variant="secondary" icon="copy" onclick={copyCmd}>{t('common.copy')}</Button>
				</div>
			</div>
			<div class="auto">
				<span class="s-row-text">
					<span class="s-row-title">{t('settings.backup.auto_check')}</span>
					<span class="s-row-desc">{t('settings.backup.auto_check_text')}</span>
				</span>
				<Toggle bind:checked={autoCheck} label={t('settings.backup.auto_check')} onchange={setAutoCheck} />
			</div>
		</div>
	</section>
{/if}

<style>
	.list {
		border-top: 1px solid var(--border-subtle);
		padding: 12px 16px;
	}
	.list summary {
		cursor: pointer;
		color: var(--text-body);
		font-size: var(--text-13);
	}
	.list ul {
		list-style: none;
		margin: 8px 0 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}
	.list li {
		display: flex;
		align-items: center;
		gap: 12px;
		font-size: var(--text-13);
	}
	.mono {
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.mono.strong {
		color: var(--text-primary);
	}
	.size {
		min-width: 64px;
		text-align: right;
	}
	.check {
		margin-top: 6px;
		color: var(--text-body);
	}
	.ver {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 14px 16px 16px;
	}
	.ver-row {
		display: flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 10px;
	}
	.notes {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}
	.body {
		white-space: pre-line;
		max-height: 140px;
		overflow: auto;
	}
	.notes a {
		color: var(--link-text);
	}
	.cmd {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 6px 6px 6px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
	}
	code {
		flex: 1;
		min-width: 0;
		overflow-x: auto;
		white-space: nowrap;
		font-family: var(--font-mono);
		font-size: var(--text-13);
	}
	.auto {
		display: flex;
		align-items: center;
		gap: 16px;
		padding-top: 12px;
		border-top: 1px solid var(--border-subtle);
	}
</style>
