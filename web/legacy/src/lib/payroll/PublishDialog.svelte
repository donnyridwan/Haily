<!-- Confirm publishing a period (Figma 06.4). Unfilled rows are listed by name and are not published. -->
<script lang="ts">
	import { Button, Dialog, Icon } from '#lib/components/index.js';
	import { formatRupiah, t } from '#lib/i18n/index.svelte.js';

	let {
		open = $bindable(false),
		period,
		filled,
		total,
		unfilled,
		busy = false,
		onconfirm
	}: {
		open?: boolean;
		period: string;
		filled: number;
		total: number;
		unfilled: string[];
		busy?: boolean;
		onconfirm: (notify: boolean) => void;
	} = $props();
	let notify = $state(true);
</script>

<Dialog bind:open width={480} title={t('payroll.publish_title', { period })} description={t('payroll.publish_text')}>
	<div class="stack">
		<div class="summary">
			<div>
				<span class="lbl">{t('payroll.col_employees')}</span>
				<span class="val sans">{filled}</span>
			</div>
			<div>
				<span class="lbl">{t('payroll.total_paid')}</span>
				<span class="val">{formatRupiah(total)}</span>
			</div>
		</div>
		{#if unfilled.length}
			<div class="note" data-tone="yellow">
				<Icon name="triangle" size={15} />
				<span>{t('payroll.publish_unfilled', { names: unfilled.join(', ') })}</span>
			</div>
		{/if}
		<label class="check"><input type="checkbox" bind:checked={notify} />{t('payroll.publish_notify')}</label>
	</div>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="send" disabled={busy || filled === 0} onclick={() => onconfirm(notify)}>{t('payroll.publish_confirm', { n: filled })}</Button>
	{/snippet}
</Dialog>

<style>
	/* Figma 06.4 spacing is tighter than the default dialog body. */
	.stack {
		display: flex;
		flex-direction: column;
		gap: 14px;
	}
	.stack .note {
		padding: 10px 12px;
		gap: 8px;
	}
	.summary {
		display: grid;
		grid-template-columns: 1fr 1fr;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
	}
	.summary > div {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
	}
	.summary > div + div {
		border-left: 1px solid var(--border-default);
	}
	.lbl {
		font-size: var(--text-12);
		line-height: var(--lh-12);
		color: var(--text-secondary);
	}
	.val {
		font-family: var(--font-mono);
		font-size: 16px;
		line-height: 16px;
		color: var(--text-primary);
	}
	.val.sans {
		font-family: var(--font-sans);
	}
</style>
