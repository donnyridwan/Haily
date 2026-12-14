/** Steps 1–2 are collected in the browser and sent together to POST /setup. */
export type BusinessDraft = { name: string; timezone: string; logo: File | null; logoUrl: string | null };
export type AdminDraft = { name: string; login: string; password: string; confirm: string; alsoEmployee: boolean };
