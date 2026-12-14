<!-- Password box with a show/hide button (frappe-ui's own Password labels it in English). -->
<template>
	<TextInput v-model="value" :type="show ? 'text' : 'password'">
		<template #suffix>
			<button type="button" class="grid size-6 place-items-center rounded-3 text-ink-gray-5 hover:bg-surface-gray-3 hover:text-ink-gray-7" :aria-label="t(show ? 'auth.hide_password' : 'auth.show_password')" @click="show = !show">
				<Icon :name="show ? 'eyeOff' : 'eye'" :size="14" />
			</button>
		</template>
	</TextInput>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { TextInput } from 'frappe-ui';
import Icon from '#lib/components/Icon.vue';
import { t } from '#lib/i18n/index.js';

const value = defineModel<string>({ default: '' });
const show = ref(false);
</script>
