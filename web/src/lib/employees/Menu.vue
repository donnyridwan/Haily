<!-- Action menu behind a "more" icon button (row and profile actions). -->
<template>
	<Dropdown :options="options" align="end">
		<template #trigger>
			<Button :variant="boxed ? 'outline' : 'ghost'" :aria-label="label" class="relative">
				<template #icon><Icon name="more" /></template>
			</Button>
		</template>
	</Dropdown>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { Button, Dropdown } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { icons, type IconName } from '#lib/components/icons.js';

export type MenuItem = { label: string; icon: IconName; onClick: () => void; danger?: boolean };

const props = withDefaults(defineProps<{ label: string; items: MenuItem[]; boxed?: boolean }>(), { boxed: false });
const options = computed(() => props.items.map((i) => ({ label: i.label, icon: icons[i.icon], onClick: i.onClick, theme: i.danger ? ('red' as const) : ('gray' as const) })));
</script>
