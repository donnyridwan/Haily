<!--
  Previous / label / next stepper used for days, months and weeks. With `pick`
  the label opens the native date (or month) picker.
-->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	let {
		label,
		prevLabel,
		nextLabel,
		onprev,
		onnext,
		pick,
		value = '',
		onpick,
		nextDisabled = false
	}: {
		label: string;
		prevLabel: string;
		nextLabel: string;
		onprev: () => void;
		onnext: () => void;
		pick?: 'date' | 'month';
		value?: string;
		onpick?: (value: string) => void;
		nextDisabled?: boolean;
	} = $props();

	let input = $state<HTMLInputElement>();
	function open() {
		try {
			input?.showPicker();
		} catch {
			input?.focus();
		}
	}
</script>

<div class="step-nav">
	<Button variant="secondary" size="md" icon="chevronLeft" aria-label={prevLabel} onclick={onprev} />
	{#if pick}
		<span class="pick">
			<button type="button" class="label-btn" onclick={open} aria-label={`${t('attendance.nav.pick_date')}: ${label}`}>
				<Icon name="calendar" size={14} />{label}
			</button>
			<input bind:this={input} class="native" type={pick} {value} tabindex="-1" aria-hidden="true" onchange={(e) => e.currentTarget.value && onpick?.(e.currentTarget.value)} />
		</span>
	{:else}
		<span class="label-btn static"><Icon name="calendar" size={14} />{label}</span>
	{/if}
	<Button variant="secondary" size="md" icon="chevronRight" aria-label={nextLabel} onclick={onnext} disabled={nextDisabled} />
</div>

<style>
	.step-nav {
		display: flex;
		align-items: center;
		gap: 4px;
	}
	.pick {
		position: relative;
		display: inline-flex;
		flex: 1;
	}
	.label-btn {
		flex: 1;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		padding: 0 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-button);
		background: var(--action-secondary-bg);
		color: var(--action-secondary-text);
		font-size: var(--text-13);
		font-weight: var(--weight-medium);
		box-shadow: var(--shadow-xs);
		white-space: nowrap;
		cursor: pointer;
	}
	.label-btn.static {
		cursor: default;
	}
	.native {
		position: absolute;
		inset: auto 0 0 0;
		width: 100%;
		height: 1px;
		opacity: 0;
		pointer-events: none;
		border: 0;
		padding: 0;
	}
	@media (max-width: 760px) {
		.step-nav {
			flex: 1;
		}
	}
</style>
