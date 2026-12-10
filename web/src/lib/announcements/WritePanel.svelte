<!-- Write an announcement (Figma 07.2): title, body, audience (all or one location), optional attachment. -->
<script lang="ts">
	import { upload, ApiError } from '#lib/api/client.js';
	import { Button, Dialog, Icon, toast } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';

	type Location = { id: number; name: string; employee_count: number };

	let {
		open = $bindable(false),
		locations,
		onpublished
	}: { open?: boolean; locations: Location[]; onpublished: () => void } = $props();

	let title = $state('');
	let body = $state('');
	let audience = $state<'all' | 'location'>('all');
	let locationId = $state('');
	let file = $state<File | null>(null);
	let busy = $state(false);
	let error = $state<ApiError | null>(null);
	let fileInput = $state<HTMLInputElement>();

	$effect(() => {
		if (open) {
			title = '';
			body = '';
			audience = 'all';
			locationId = '';
			file = null;
			error = null;
		}
	});

	const everyone = $derived(locations.reduce((n, l) => n + l.employee_count, 0));
	const fieldError = (f: string) => (error?.field === f ? tError(error.code) : null);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (audience === 'location' && !locationId) {
			error = new ApiError(400, 'validation.required', 'location_id');
			return;
		}
		busy = true;
		error = null;
		try {
			await upload('/announcements', {
				title,
				body,
				location_id: audience === 'location' ? locationId : null,
				file
			});
			toast.show(t('announcements.published'), 'ok');
			open = false;
			onpublished();
		} catch (err) {
			error = err instanceof ApiError ? err : new ApiError(0, 'unknown');
			if (!error.field) toast.show(tError(error.code), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:open panel width={520} title={t('announcements.write')}>
	<form id="announcement-form" class="form" onsubmit={submit}>
		<div class="field">
			<label class="label" for="ann-title">{t('announcements.f_title')}</label>
			<input id="ann-title" class="input" maxlength="120" required bind:value={title} aria-invalid={!!fieldError('title')} />
			{#if fieldError('title')}<span class="field-error">{fieldError('title')}</span>{/if}
		</div>
		<div class="field">
			<label class="label" for="ann-body">{t('announcements.f_body')}</label>
			<textarea id="ann-body" class="textarea" rows="4" maxlength="5000" required bind:value={body} aria-invalid={!!fieldError('body')}></textarea>
			{#if fieldError('body')}<span class="field-error">{fieldError('body')}</span>{/if}
		</div>
		<fieldset class="field audience">
			<legend class="label">{t('announcements.f_audience')}</legend>
			<label class="radio-card" class:selected={audience === 'all'}>
				<input type="radio" name="audience" value="all" bind:group={audience} />
				<span class="grow">{t('announcements.all_employees')}</span>
				<span class="meta">{t('announcements.people', { n: everyone })}</span>
			</label>
			{#if locations.length > 0}
				<label class="radio-card" class:selected={audience === 'location'}>
					<input type="radio" name="audience" value="location" bind:group={audience} />
					<span class="grow">{t('announcements.one_location')}</span>
					<select
						class="loc"
						aria-label={t('announcements.choose_location')}
						bind:value={locationId}
						onchange={() => (audience = 'location')}
						aria-invalid={!!fieldError('location_id')}
					>
						<option value="">{t('announcements.choose_location')}</option>
						{#each locations as l (l.id)}<option value={String(l.id)}>{l.name} · {t('announcements.people', { n: l.employee_count })}</option>{/each}
					</select>
				</label>
			{/if}
			{#if fieldError('location_id')}<span class="field-error">{fieldError('location_id')}</span>{/if}
		</fieldset>
		<div class="field">
			<span class="label">{t('common.attachment')} <span class="opt">{t('common.optional')}</span></span>
			<div class="file" class:invalid={!!fieldError('file')}>
				<Icon name="paperclip" size={15} />
				<button type="button" class="pick ellipsis" onclick={() => fileInput?.click()}>
					{file ? file.name : t('announcements.choose_file')}
				</button>
				{#if file}
					<button type="button" class="clear" aria-label={t('announcements.remove_file')} onclick={() => (file = null)}>
						<Icon name="x" size={14} />
					</button>
				{/if}
				<input
					bind:this={fileInput}
					type="file"
					accept="application/pdf,image/jpeg,image/png,image/webp"
					hidden
					onchange={(e) => {
						file = e.currentTarget.files?.[0] ?? null;
						e.currentTarget.value = '';
					}}
				/>
			</div>
			<span class="help">{t('announcements.file_help')}</span>
			{#if fieldError('file')}<span class="field-error">{fieldError('file')}</span>{/if}
		</div>
		<div class="info">
			<Icon name="info" size={15} />
			<span>{t('announcements.write_note')}</span>
		</div>
	</form>
	{#snippet footer()}
		<Button variant="secondary" size="md" onclick={() => (open = false)}>{t('common.cancel')}</Button>
		<Button size="md" icon="send" type="submit" form="announcement-form" disabled={busy}>{t('announcements.publish')}</Button>
	{/snippet}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}
	.audience {
		margin: 0;
		padding: 0;
		border: 0;
		gap: 8px;
	}
	.audience legend {
		padding: 0;
		margin-bottom: 8px;
	}
	.radio-card {
		display: flex;
		align-items: center;
		gap: 10px;
		min-height: 42px;
		padding: 6px 12px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		cursor: pointer;
	}
	.radio-card.selected {
		border-color: var(--icon-primary);
	}
	.radio-card input {
		width: 16px;
		height: 16px;
		margin: 0;
		accent-color: var(--action-primary-bg);
	}
	.grow {
		flex: 1;
	}
	.meta {
		font-size: var(--text-13);
		color: var(--text-secondary);
	}
	.loc {
		max-width: 220px;
		border: 0;
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-13);
		text-align: right;
		outline: none;
		cursor: pointer;
	}
	.loc[aria-invalid='true'] {
		color: var(--status-red-text);
	}
	.opt {
		font-weight: var(--weight-regular);
		color: var(--text-secondary);
	}
	.file {
		display: flex;
		align-items: center;
		gap: 8px;
		height: 38px;
		padding: 0 10px 0 11px;
		border: 1px solid var(--border-default);
		border-radius: var(--radius-md);
		color: var(--icon-secondary);
	}
	.file.invalid {
		border-color: var(--status-red-text);
	}
	.pick {
		flex: 1;
		min-width: 0;
		border: 0;
		background: none;
		padding: 0;
		text-align: left;
		color: var(--text-primary);
		cursor: pointer;
	}
	.clear {
		display: grid;
		place-items: center;
		border: 0;
		background: none;
		color: var(--icon-secondary);
		cursor: pointer;
		padding: 4px;
		border-radius: var(--radius-sm);
	}
	.info {
		display: flex;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--radius-md);
		background: var(--bg-subtle);
		border: 1px solid var(--border-subtle);
		color: var(--text-body);
		font-size: var(--text-13);
		line-height: var(--lh-13);
	}
	.info :global(svg) {
		flex: none;
		margin-top: 1px;
	}
</style>
