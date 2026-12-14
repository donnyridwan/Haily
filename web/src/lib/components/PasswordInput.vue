<!-- Password field with a translated show/hide toggle (frappe-ui's own Password speaks English). -->
<template>
	<TextInput v-bind="$attrs" v-model="value" :type="shown ? 'text' : 'password'">
		<template #prefix><Icon name="lock" :size="14" class="text-ink-gray-5" /></template>
		<template #suffix>
			<button type="button" class="grid place-items-center text-ink-gray-5 hover:text-ink-gray-7" :aria-label="t(shown ? 'auth.hide_password' : 'auth.show_password')" :aria-pressed="shown" @click="shown = !shown">
				<Icon :name="shown ? 'eyeOff' : 'eye'" :size="14" />
			</button>
		</template>
	</TextInput>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { TextInput } from 'frappe-ui';
import { t } from '#lib/i18n/index.js';
import Icon from './Icon.vue';

defineOptions({ inheritAttrs: false });
const value = defineModel<string>({ default: '' });
const shown = ref(false);
</script>
