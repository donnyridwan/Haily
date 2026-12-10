<!-- Error while loading a screen, with a retry button. -->
<script lang="ts">
	import { Button, Icon } from '#lib/components/index.js';
	import { t, tError } from '#lib/i18n/index.svelte.js';

	let { code, onretry }: { code: string; onretry: () => void } = $props();
</script>

<div class="note" data-tone="red" role="alert">
	<Icon name="alert" size={15} />
	<span class="spacer">{tError(code)}</span>
	<Button variant="secondary" onclick={onretry}>{t('common.retry')}</Button>
</div>
