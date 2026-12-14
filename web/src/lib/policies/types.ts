/** API shapes for company policies (server/src/routes/policies.rs). */
type Base = {
	id: number;
	title: string;
	body: string;
	location_id: number | null;
	location_name: string | null;
	attachment_name: string | null;
	version: number;
	updated_at: string;
};
/** Admin view: `acked` counts confirmations of the current version. */
export type AdminPolicy = Base & { acked: number; audience: number };
/** Employee view: `acked` is whether I confirmed the current version. */
export type MyPolicy = Base & { acked: boolean };
export type Acks = { acked: { name: string; at: string }[]; pending: { name: string }[] };
