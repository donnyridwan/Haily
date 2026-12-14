<!--
  Invite link (03.4) or password reset link (03.11): copy, share via WhatsApp,
  and when it expires.
-->
<script lang="ts">
	import { Button, Dialog, Icon } from '#lib/components/index.js';
	import { formatDate } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { fullUrl, tsDate } from './labels.js';
	import { firstName, waShareUrl } from './logic.js';
	import type { LinkCreated } from './types.js';

	let { open = $bindable(false), link, name }: { open?: boolean; link: LinkCreated | null; name: string } = $props();

	let copied = $state(false);
	const url = $derived(link ? fullUrl(link.path) : '');
	const first = $derived(firstName(name));
	const invite = $derived(link?.kind === 'invite');
	const message = $derived(t(invite ? 'employees.link.wa_invite' : 'employees.link.wa_reset', { name: first, business: session.info?.business.name ?? '', url }));

	async function copy() {
		try {
			await navigator.clipboard.writeText(url);
		} catch {
			// Clipboard blocked (http, old browser): select the text so it can be copied by hand.
			const el = document.getElementById('invite-url');
			if (el) getSelection()?.selectAllChildren(el);
			return;
		}
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}
</script>

<Dialog bind:open title={invite ? t('employees.link.invite_title', { name }) : t('employees.link.reset_title')} width={480} description={link ? t(invite ? 'employees.link.invite_text' : 'employees.link.reset_text', { name: first }) : undefined}>
	{#if link}
		<div class="link-row">
			<Icon name={invite ? 'link' : 'key'} size={15} />
			<span id="invite-url" class="url" aria-label={t('employees.link.url')}>{url.replace(/^https?:\/\//, '')}</span>
			<Button variant="secondary" size="md" icon={copied ? 'check' : 'copy'} onclick={copy}>{copied ? t('common.copied') : t('common.copy')}</Button>
		</div>
		<a class="wa" href={waShareUrl(message)} target="_blank" rel="noopener noreferrer">
			<Icon name="message" size={15} />{t('employees.link.whatsapp')}
		</a>
		<p class="note"><Icon name="clock" size={15} /><span>
				{invite
					? t('employees.link.invite_note', { date: formatDate(tsDate(link.expires_at), { weekday: true }), name: first })
					: t('employees.link.reset_note', { name: first })}
			</span></p>
	{/if}
	{#snippet footer()}
		<Button size="md" onclick={() => (open = false)}>{t('common.done')}</Button>
	{/snippet}
</Dialog>

<style>
	.link-row {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 40px;
		padding: 0 4px 0 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
		color: var(--icon-secondary);
	}
	.url {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: var(--font-mono);
		font-size: var(--text-13);
		color: var(--text-primary);
		user-select: all;
	}
	.wa {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-button);
		background: var(--action-secondary-bg);
		color: var(--action-secondary-text);
		box-shadow: var(--shadow-xs);
		text-decoration: none;
		font-size: var(--text-14);
	}
	.wa:hover {
		background: var(--bg-subtle);
	}
	.note {
		margin: 0;
		align-items: flex-start;
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
	}
	.note :global(.icon) {
		flex: none;
		color: var(--icon-secondary);
		margin-top: 1px;
	}
</style>
