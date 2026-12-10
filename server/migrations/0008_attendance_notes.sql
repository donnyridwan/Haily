-- Optional note from the employee for a clock-in/out (e.g. why it was off-site).
ALTER TABLE attendance ADD COLUMN in_note TEXT;
ALTER TABLE attendance ADD COLUMN out_note TEXT;
