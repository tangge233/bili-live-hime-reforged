export interface AppCookie {
  name: string;
  value: string;
}

export interface ParentArea {
  id: string;
  name: string;
  list: Area[];
}

export interface Area {
  id: string;
  name: string;
}

export interface Stream {
  type: string;
  address: string;
  key: string;
}

export interface AppConfig {
  cookies: AppCookie[];
  areaList: ParentArea[];
  theme: "light" | "dark";
  uid: number;
  avatar: string | null;
  username: string | null;
  roomId: number;
  roomTitle: string;
  titleHistory: string[];
  categoryId: string;
  areaId: string;
  areaHistory: string[];
  img_url: string;
  sub_url: string;
  roomToken: string;
  isOpenLive: boolean;
  streams: Stream[];
  danmakuSyncWithLive: boolean;
  danmakuAutoConnectOnStart: boolean;
  closeToTray: boolean;
  relayEnabled: boolean;
  relayPort: number;
  relayStreamKey: string;
  relayAutoStartLive: boolean;
  relayAutoStopLive: boolean;
  liveProtocolAgreed: boolean;
}

export const DEFAULT_CONFIG: AppConfig = {
  cookies: [],
  areaList: [],
  theme: "light",
  uid: 0,
  avatar: null,
  username: null,
  roomId: 0,
  roomTitle: "",
  titleHistory: [],
  categoryId: "",
  areaId: "",
  areaHistory: [],
  img_url: "",
  sub_url: "",
  roomToken: "",
  isOpenLive: false,
  streams: [],
  danmakuSyncWithLive: true,
  danmakuAutoConnectOnStart: true,
  closeToTray: true,
  relayEnabled: false,
  relayPort: 1935,
  relayStreamKey: "hime",
  relayAutoStartLive: true,
  relayAutoStopLive: true,
  liveProtocolAgreed: false,
};
