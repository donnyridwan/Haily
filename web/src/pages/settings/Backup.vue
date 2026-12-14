<!-- 08.9 Backup & updates: daily backups on the server, download a zip, app version + update check. -->
<template>
	<SettingsTitle :title="t('settings.nav.backup')" :subtitle="t('settings.backup.subtitle')" />

	<LoadError v-if="loadError" :code="loadError" @retry="load" />
	<p v-else-if="!backups" class="text-p-sm text-ink-gray-5">{{ t('common.loading') }}</p>
	<template v-else>
		<SettingsCard icon="database" :title="t('settings.backup.data_title')">
			<SettingsRow
				:title="t('settings.backup.daily')"
				:description="backups.length ? t('settings.backup.daily_last', { when: when(backups[0].created_at), size: formatBytes(backups[0].size, i18n.locale), n: backups.length }) : t('settings.backup.daily_none')"
			>
				<StatusBadge tone="green" :label="t('status.active')" />
			</SettingsRow>
			<SettingsRow :title="t('settings.backup.now')" :description="t('settings.backup.now_text')">
				<Button :disabled="creating" :label="t('settings.backup.now')" @click="backupNow"><template #prefix><Icon name="refresh" /></template></Button>
			</SettingsRow>
			<SettingsRow :title="t('settings.backup.download')" :description="t('settings.backup.download_text')">
				<template #below><Checkbox v-model="withPhotos" class="mt-1.5" :label="t('settings.backup.with_photos')" /></template>
				<Button :label="t('settings.backup.download')" @click="go(`/api/v1/settings/backups/download${withPhotos ? '?photos=true' : ''}`)"><template #prefix><Icon name="download" /></template></Button>
			</SettingsRow>
			<details v-if="backups.length" class="border-t border-outline-gray-1 px-4 py-3">
				<summary class="cursor-pointer text-sm text-ink-gray-7">{{ t('settings.backup.list_title', { n: backups.length }) }}</summary>
				<ul class="mt-2 flex flex-col gap-1.5">
					<li v-for="b in backups" :key="b.name" class="flex items-center gap-3 text-sm text-ink-gray-7">
						<span class="min-w-0 flex-1 truncate">{{ kind(b.name) }}</span>
						<span class="tabular-nums text-ink-gray-5">{{ when(b.created_at) }}</span>
						<span class="min-w-16 text-right tabular-nums text-ink-gray-5 max-md:hidden">{{ formatBytes(b.size, i18n.locale) }}</span>
						<Button variant="ghost" size="sm" :aria-label="t('settings.backup.download_one', { name: kind(b.name) })" @click="go(`/api/v1/settings/backups/download?name=${encodeURIComponent(b.name)}`)">
							<template #icon><Icon name="download" /></template>
						</Button>
					</li>
				</ul>
			</details>
		</SettingsCard>

		<SettingsCard icon="refresh" :title="t('settings.backup.version_title')">
			<div class="flex flex-col gap-4 px-4 pb-4 pt-3.5">
				<div class="flex flex-wrap items-center gap-2.5">
					<span class="text-base text-ink-gray-5">{{ t('settings.backup.installed') }}</span>
					<span class="font-mono text-base text-ink-gray-8">{{ version ? `v${version.replace(/^v/, '')}` : '–' }}</span>
					<span class="flex-1"></span>
					<span v-if="check === 'checking'" class="text-p-sm text-ink-gray-5">{{ t('settings.backup.checking') }}</span>
					<template v-else-if="check === 'done' && release">
						<StatusBadge v-if="newer" tone="blue" :label="t('settings.backup.available', { v: release.tag_name.replace(/^v/, '') })" />
						<StatusBadge v-else tone="green" :label="t('settings.backup.up_to_date')" />
					</template>
					<span v-else-if="check === 'none'" class="text-p-sm text-ink-gray-5">{{ t('settings.backup.no_releases') }}</span>
					<span v-else-if="check === 'failed'" class="text-p-sm text-ink-gray-5">{{ t('settings.backup.check_failed') }}</span>
					<Button :disabled="check === 'checking'" :label="t('settings.backup.check')" @click="checkUpdate"><template #prefix><Icon name="refresh" /></template></Button>
				</div>
				<Note v-if="newer && release">
					<div class="flex flex-col gap-1">
						<span class="font-medium text-ink-gray-8">{{ release.name || release.tag_name }}</span>
						<span v-if="release.body" class="max-h-36 overflow-auto whitespace-pre-line">{{ release.body }}</span>
						<a :href="release.html_url" target="_blank" rel="noopener noreferrer" class="text-ink-blue-6 underline">{{ t('settings.backup.open_release') }}</a>
					</div>
				</Note>
				<div class="flex flex-col gap-1.5">
					<span class="text-base-medium text-ink-gray-8">{{ t('settings.backup.update_how') }}</span>
					<span class="text-p-sm text-ink-gray-5">{{ t('settings.backup.update_text') }}</span>
					<div class="flex items-center gap-2 rounded border border-outline-gray-2 bg-surface-gray-1 py-1.5 pl-3 pr-1.5">
						<code class="min-w-0 flex-1 overflow-x-auto whitespace-nowrap font-mono text-sm text-ink-gray-8">{{ UPDATE_CMD }}</code>
						<Button :label="t('common.copy')" @click="copyCmd"><template #prefix><Icon name="copy" /></template></Button>
					</div>
				</div>
				<div class="flex items-center gap-4 border-t border-outline-gray-1 pt-3">
					<span class="flex min-w-0 flex-1 flex-col gap-0.5">
						<span class="text-base-medium text-ink-gray-8">{{ t('settings.backup.auto_check') }}</span>
						<span class="text-p-sm text-ink-gray-5">{{ t('settings.backup.auto_check_text') }}</span>
					</span>
					<Toggle v-model:checked="autoCheck" :label="t('settings.backup.auto_check')" @change="setAutoCheck" />
				</div>
			</div>
		</SettingsCard>
	</template>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Button, Checkbox } from 'frappe-ui';
import { ApiError, get, patch, post, type Health } from '#lib/api/client.js';
import { Icon, StatusBadge, toast } from '#lib/components/index.js';
import { formatClock, formatDate, isoDate } from '#lib/format.js';
import { i18n, t, tError } from '#lib/i18n/index.js';
import { session } from '#lib/session.js';
import LoadError from '#lib/settings/LoadError.vue';
import Note from '#lib/settings/Note.vue';
import SettingsCard from '#lib/settings/SettingsCard.vue';
import SettingsRow from '#lib/settings/SettingsRow.vue';
import SettingsTitle from '#lib/settings/SettingsTitle.vue';
import Toggle from '#lib/settings/Toggle.vue';
import { compareVersions, formatBytes } from '#lib/settings/logic.js';
import type { Backup, BusinessSettings } from '#lib/settings/types.js';

const RELEASES = 'https://api.github.com/repos/donnyridwan/Haily/releases/latest';
const UPDATE_CMD = 'docker compose pull && docker compose up -d';

const backups = ref<Backup[] | null>(null);
const loadError = ref<string | null>(null);
const creating = ref(false);
const withPhotos = ref(false);
const autoCheck = ref(true);
const version = ref(session.pub?.version ?? '');

type Release = { tag_name: string; name: string | null; body: string | null; html_url: string };
const release = ref<Release | null>(null);
const check = ref<'idle' | 'checking' | 'none' | 'failed' | 'done'>('idle');
const newer = computed(() => !!release.value && !!version.value && compareVersions(release.value.tag_name, version.value) > 0);

async function load() {
	loadError.value = null;
	try {
		const [list, biz] = await Promise.all([get<{ rows: Backup[] }>('/settings/backups'), get<BusinessSettings>('/settings/business')]);
		backups.value = list.rows;
		autoCheck.value = biz.update_check;
	} catch (err) {
		loadError.value = err instanceof ApiError ? err.code : 'unknown';
	}
}
onMounted(() => {
	load().then(() => {
		if (autoCheck.value) checkUpdate();
	});
	if (!version.value) get<Health>('/health').then((h) => (version.value = h.version)).catch(() => {});
});

function when(at: string): string {
	return `${formatDate(isoDate(new Date(at), session.tz))} ${formatClock(at, session.tz)}`;
}
function kind(name: string): string {
	if (name.startsWith('daily-')) return t('settings.backup.kind_daily');
	if (name.startsWith('manual-')) return t('settings.backup.kind_manual');
	return t('settings.backup.kind_migration');
}
/** Downloads are plain GETs the server answers with a zip (the page stays). */
function go(url: string) {
	window.location.href = url;
}

async function backupNow() {
	creating.value = true;
	try {
		await post('/settings/backups');
		toast.show(t('settings.backup.created'));
		await load();
	} catch (err) {
		toast.show(tError(err instanceof ApiError ? err.code : 'unknown'), 'error');
	} finally {
		creating.value = false;
	}
}

async function checkUpdate() {
	check.value = 'checking';
	try {
		const res = await fetch(RELEASES, { headers: { Accept: 'application/vnd.github+json' }, credentials: 'omit' });
		if (res.status === 404) {
			release.value = null;
			check.value = 'none';
			return;
		}
		if (!res.ok) throw new Error(String(res.status));
		release.value = (await res.json()) as Release;
		check.value = 'done';
	} catch {
		check.value = 'failed';
	}
}
async function setAutoCheck(v: boolean) {
	try {
		await patch('/settings/business', { update_check: v });
		if (v && check.value === 'idle') checkUpdate();
	} catch (err) {
		autoCheck.value = !v;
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
