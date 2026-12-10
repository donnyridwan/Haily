<script lang="ts">
	import { page } from '$app/state';
	import LinkPage from '#lib/auth/LinkPage.svelte';
</script>

<LinkPage token={page.params.token ?? ''} />
