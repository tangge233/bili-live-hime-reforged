export interface ContributionMedal {
  medal_name: string;
  level: number;
  medal_color_start: number;
  medal_color_end: number;
  medal_color_border: number;
  is_light: number;
}

export interface ContributionRankItem {
  uid: number;
  name: string;
  face: string;
  rank: number;
  score: number;
  wealthLevel: number;
  medalInfo: ContributionMedal | null;
}
