/** Phone or laptop layout. One breakpoint for the whole app: Tailwind's `md` (768px). */
import { reactive } from 'vue';

const query = typeof window !== 'undefined' ? window.matchMedia('(max-width: 767.98px)') : null;

export const viewport = reactive({ phone: query?.matches ?? false });
query?.addEventListener('change', (e) => (viewport.phone = e.matches));
