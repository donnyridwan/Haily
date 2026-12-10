/** Announcement API shapes (server/src/routes/info.rs). */
export type Announcement = {
	id: number;
	title: string;
	body: string;
	location_id: number | null;
	location_name: string | null;
	attachment_name: string | null;
	author_name: string | null;
	created_at: string;
	read: boolean;
	read_count: number;
	audience: number;
};

export type Read = { employee_id: number; name: string; read_at: string | null };
