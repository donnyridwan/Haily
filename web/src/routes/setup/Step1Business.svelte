<!-- 01.2 Setup 1 · business: name, logo (uploaded after the account exists), time zone. -->
<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import LogoField from '#lib/settings/LogoField.svelte';
	import { TIMEZONES, tzLabelKey } from '#lib/settings/logic.js';
	import type { BusinessDraft } from './types.js';

	let { draft = $bindable(), onnext }: { draft: BusinessDraft; onnext: () => void } = $props();

	function setLogo(file: File) {
		if (draft.logoUrl) URL.revokeObjectURL(draft.logoUrl);
		draft.logo = file;
		draft.logoUrl = URL.createObjectURL(file);
	}
	function removeLogo() {
		if (draft.logoUrl) URL.revokeObjectURL(draft.logoUrl);
		draft.logo = null;
		draft.logoUrl = null;
	}
</script>

<form id="step-form" class="fields" onsubmit={(e) => (e.preventDefault(), onnext())}>
	<label class="field">
		<span class="label">{t('setup.business_name')}</span>
		<!-- svelte-ignore a11y_autofocus -->
		<input class="input" bind:value={draft.name} required maxlength="100" autocomplete="organization" autofocus />
	</label>
	<div class="field">
		<span class="label">{t('setup.logo')} <span class="opt">{t('common.optional')}</span></span>
		<LogoField dashed src={draft.logoUrl} name={draft.name} filename={draft.logo?.name} onfile={setLogo} onremove={removeLogo} />
	</div>
	<label class="field">
		<span class="label">{t('setup.timezone')}</span>
		<select class="select s-select" bind:value={draft.timezone}>
			{#each TIMEZONES as tz (tz)}<option value={tz}>{t(tzLabelKey(tz))}</option>{/each}
		</select>
		<span class="help">{t('setup.timezone_help')}</span>
	</label>
</form>

<style>
	.opt {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
</style>
