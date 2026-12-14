<!-- Password reset link (/r/<token>): set a new password and sign in. -->
<template><LinkPage :token="String(route.params.token ?? '')" /></template>

<script setup lang="ts">
import { useRoute } from 'vue-router';
import LinkPage from '#lib/auth/LinkPage.vue';

const route = useRoute();
</script>
