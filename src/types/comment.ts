export interface Comment {
  id: string;
  uid?: number;
  username: string;
  avatar?: string;
  message: string;
  timestamp: Date;
  type: "chat" | "superchat" | "gift" | "enter";
  badge?: string;
  giftName?: string;
  giftCount?: number;
  amount?: number;
}

export interface CommentUser {
  uid: number;
  username: string;
  avatar?: string;
}
