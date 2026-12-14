<!-- 01.6 Setup 5 · leave: yearly allowance and which leave types employees can request. -->
<script lang="ts">
	import { onMount } from 'svelte';
	import { ApiError, get, patch } from '#lib/api/client.js';
	import { Icon, type IconName } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import LoadError from '#lib/settings/LoadError.svelte';
	import NumberUnit from '#lib/settings/NumberUnit.svelte';
	import Toggle from '#lib/settings/Toggle.svelte';
	import { leaveTypeName } from '#lib/settings/names.js';
	import type { BusinessSettings, LeaveType } from '#lib/settings/types.js';

	let { busy = $bindable(false), ondone }: { busy?: boolean; ondone: () => void } = $props();

	let days = $state(12);
	let types = $state<LeaveType[] | null>(null);
	let initial = new Map<number, boolean>();
	let loadError = $state<string | null>(null);
	let error = $state<string | null>(null);

	const ICONS: Record<string, IconName> = { annual: 'sun', sick: 'heart', personal: 'calendar' };

	async function load() {
		loadError = null;
		try {
			const [biz, lt] = await Promise.all([get<BusinessSettings>('/settings/business'), get<LeaveType[]>('/leave-types')]);
			days = biz.default_leave_days;
			initial = new Map(lt.map((x) => [x.id, x.active]));
			types = lt;
		} catch (err) {
			loadError = err instanceof ApiError ? err.code : 'unknown';
		}
	}
	onMount(load);

	function sub(lt: LeaveType): string {
		if (lt.deducts_quota) return t('setup.type_deducts');
		if (lt.needs_attachment) return t('setup.type_attachment');
		return t('setup.type_no_deduct');
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = null;
		try {
			for (const lt of types ?? []) {
				if (initial.get(lt.id) !== lt.active) await patch(`/settings/leave-types/${lt.id}`, { active: lt.active });
			}
			await patch('/settings/business', { default_leave_days: Number(days) || 0 });
			await session.refresh();
			ondone();
		} catch (err) {
			error = err instanceof ApiError ? err.code : 'unknown';
		} finally {
			busy = false;
		}
	}
</script>

{#if loadError}
	<LoadError code={loadError} onretry={load} />
{:else if !types}
	<p class="hint">{t('common.loading')}</p>
{:else}
	<form id="step-form" class="fields" onsubmit={submit}>
		<div class="field half">
			<label class="label" for="setup-days">{t('setup.annual_days')}</label>
			<NumberUnit id="setup-days" bind:value={days} unit={t('setup.days_per_year')} min={0} max={365} />
		</div>
		<div class="field">
			<span class="label">{t('setup.active_types')}</span>
			<ul class="types">
				{#each types as lt (lt.id)}
					<li>
						<span class="tile"><Icon name={ICONS[lt.code ?? ''] ?? 'file'} size={14} /></span>
						<span class="text">
							<span class="title">{leaveTypeName(lt)}</span>
							<span class="small muted">{sub(lt)}</span>
						</span>
						<Toggle bind:checked={lt.active} label={leaveTypeName(lt)} />
					</li>
				{/each}
			</ul>
			<span class="help">{t('setup.types_help')}</span>
		</div>
		{#if error}<p class="field-error" role="alert">{tError(error)}</p>{/if}
	</form>
{/if}

<style>
	.half {
		max-width: 254px;
	}
	.types {
		list-style: none;
		margin: 0;
		padding: 0;
		border: 1px solid var(--border-default);
		border-radius: 10px;
	}
	.types li {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 48px;
		padding: 6px 14px;
	}
	.types li + li {
		border-top: 1px solid var(--border-subtle);
	}
	.tile {
		display: grid;
		place-items: center;
		flex: none;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		background: var(--bg-muted);
		color: var(--icon-primary);
	}
	.text {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.title {
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
	}
	@media (max-width: 760px) {
		.half {
			max-width: none;
		}
	}
</style>
