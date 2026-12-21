export type Heading = {
  id: string;
  level: number;
  todo: string;
  priority: string;
  title: string;
  tags: string[];
  body: string;
  source: string;
  children: Heading[];
};

export type Outline = {
  roots: Heading[];
  tags: { name: string; count: number }[];
};

export type Site = {
  id: string;
  name: string;
  client: string;
  email: string;
  tagline: string;
  about: string;
  phone: string;
  location: string;
  home: string;
  services: string;
  contact: string;
  updated_at: number;
  theme_mode: string;
  primary: string;
  font: string;
  spacing: string;
  align: string;
  built: boolean;
};

export type Step = { n: string; i: number; v: number; fx: string };

export type Song = {
  name: string;
  bpm: number;
  lpb: number;
  tracks: number;
  editStep: number;
  octave: number;
  order: number[];
  patterns: { name: string; rows: Step[][] }[];
  instruments: { name: string; patch: Record<string, string | number> }[];
};

export type SongRecord = { id: string; song: Song };
