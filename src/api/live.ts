import { request, type RequestContext } from "@/lib/api";
import type { ParentArea } from "@/types/config";
import { encWbi } from "@/lib/wbi";
import { appSign } from "@/lib/app-sign";
import type { RoomAuth, WbiKeys } from "@/composables/useRequestContext";

const BASE_URL = "https://api.live.bilibili.com";

interface RoomId {
  room_id: number;
}

interface RoomInfo {
  room_id: number;
  live_status: number;
  title: string;
  area_id: number | string;
  parent_area_id: number | string;
}

interface RoomTokenInfo {
  token: string;
  host_list: {
    host: string;
    port: number;
    wss_port: number;
    ws_port: number;
  }[];
}

interface LiveVersion {
  curr_version: string;
  build: number;
}

interface StartLive {
  code: number;
  data: {
    qr: string;
    rtmp: {
      addr: string;
      code: string;
    };
    protocols: {
      protocol: string;
      addr: string;
      code: string;
      new_link: string;
      provider: string;
    }[];
  };
  message: string;
}

interface RoomAdmins {
  page: {
    total_page: number;
    total_count: number;
  };
  data:
    | {
        uid: number;
        uname: string;
        face: string;
        ctime: string;
      }[]
    | null;
  max_room_anchors_number: number;
}

export interface SilentUser {
  tuid: number; // 被封禁用户 UID
  tname: string; // 被封禁用户昵称
  uid: number; // 操作者 UID
  name: string; // 操作者昵称
  ctime: string;
  face: string;
  block_end_time: string;
}

interface SilentUserPage {
  data: SilentUser[];
  total: number;
  total_page: number;
}

interface SearchUser {
  items: {
    uid: number;
    face: string;
    uname: string;
  }[];
}

export type RoomSilentType = "off" | "wealth" | "medal" | "member";

interface RoomSilent {
  type: RoomSilentType | "";
  level: number;
  second: number;
  expire_time: number;
  minute: number;
}

export interface ContributionRankItem {
  uid: number;
  name: string;
  face: string;
  rank: number;
  score: number;
  wealth_level: number;
  medal_info: {
    medal_name: string;
    level: number;
    guard_level: number;
    is_light: number;
    medal_color_start: number;
    medal_color_end: number;
    medal_color_border: number;
  };
}

interface ContributionRank {
  item: ContributionRankItem[] | null;
}

interface KeywordList {
  keyword_list: {
    keyword: string;
  }[];
  max_limit: number;
}

export async function getRoomId(
  uid: number,
  context: RequestContext,
): Promise<RoomId> {
  return request<RoomId>(
    BASE_URL,
    `/room/v2/Room/room_id_by_uid?uid=${uid}`,
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );
}

export async function getRoomInfo(
  roomId: number,
  context: RequestContext,
): Promise<RoomInfo> {
  return request<RoomInfo>(
    BASE_URL,
    `/room/v1/Room/get_info?room_id=${roomId}`,
    {
      headers: {
        Origin: "https://live.bilibili.com",
        Referer: "https://live.bilibili.com/",
      },
    },
    context,
  );
}

export async function getAreaList(
  context: RequestContext,
): Promise<ParentArea[]> {
  const areas = await request<ParentArea[]>(
    BASE_URL,
    "/room/v1/Area/getList?show_pinyin=1",
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );

  // The API returns parent area ids as numbers but child area ids as
  // strings. Normalize both to strings so the value selected in a dropdown
  // keeps matching the same area after a restart.
  return areas.map((parent) => ({
    ...parent,
    id: String(parent.id ?? ""),
    list: (parent.list ?? []).map((area) => ({
      ...area,
      id: String(area.id ?? ""),
      parent_id: area.parent_id == null ? "" : String(area.parent_id),
    })),
  }));
}

export async function getRoomToken(
  roomId: number,
  wbi: WbiKeys,
  context: RequestContext,
): Promise<RoomTokenInfo> {
  const query = encWbi({ id: roomId, type: 0 }, wbi.imgKey, wbi.subKey);
  return request<RoomTokenInfo>(
    BASE_URL,
    `/xlive/web-room/v1/index/getDanmuInfo?${query}`,
    {
      headers: {
        origin: "https://live.bilibili.com",
        referer: "https://live.bilibili.com/",
      },
    },
    context,
  );
}

export async function getLiveVersion(
  context: RequestContext,
): Promise<LiveVersion> {
  const verQueryParams = {
    system_version: String(2),
    ts: String(Date.now()),
  };
  return request<LiveVersion>(
    BASE_URL,
    `/xlive/app-blink/v1/liveVersionInfo/getHomePageLiveVersion?${appSign(verQueryParams)}`,
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );
}

export async function updateRoomTitle(
  title: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<[]>(
    BASE_URL,
    `/room/v1/Room/update`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: String(auth.roomId),
        csrf: auth.csrf,
        csrf_token: auth.csrf,
        title: title,
        platform: "pc_link",
      },
    },
    context,
  );
}

export async function updateRoomArea(
  areaId: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<[]>(
    BASE_URL,
    `/room/v1/Room/update`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: String(auth.roomId),
        csrf: auth.csrf,
        csrf_token: auth.csrf,
        area_id: areaId,
        platform: "pc_link",
      },
    },
    context,
  );
}

export async function startLive(
  version: string,
  build: string,
  areaId: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<StartLive> {
  return request<StartLive>(
    BASE_URL,
    `/room/v1/Room/startLive`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: String(auth.roomId),
        platform: "pc_link",
        backup_stream: "0",
        csrf: auth.csrf,
        csrf_token: auth.csrf,
        area_v2: areaId,
        version: version,
        build: build,
        ts: String(Date.now()),
      },
    },
    context,
    // startLive reports verification requirements through `code`, so the
    // shared envelope check must not reject those responses.
    { sign: true, raw: true },
  );
}

export async function stopLive(
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<[]>(
    BASE_URL,
    `/room/v1/Room/stopLive`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: String(auth.roomId),
        csrf: auth.csrf,
        platform: "pc_link",
        csrf_token: auth.csrf,
      },
    },
    context,
  );
}

export async function sendComment(
  comment: string,
  auth: RoomAuth,
  wbi: WbiKeys,
  context: RequestContext,
): Promise<void> {
  const query = encWbi({ web_location: 444.8 }, wbi.imgKey, wbi.subKey);
  await request<[]>(
    BASE_URL,
    `/msg/send?${query}`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        msg: comment,
        color: String(16777215),
        fontsize: String(25),
        rnd: String(Date.now()),
        roomid: String(auth.roomId),
        csrf_token: auth.csrf,
        csrf: auth.csrf,
      },
    },
    context,
  );
}

export async function getRoomAdmins(
  page: number,
  context: RequestContext,
): Promise<RoomAdmins> {
  return request<RoomAdmins>(
    BASE_URL,
    `/xlive/app-ucenter/v1/roomAdmin/get_by_anchor?page=${page}`,
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );
}

export async function addRoomAdmin(
  id: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-ucenter/v1/roomAdmin/appoint`,
    {
      method: "POST",
      headers: {
        origin: "https://live.bilibili.com",
      },
      data: {
        admin: id,
        admin_level: "1",
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function deleteRoomAdmin(
  id: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/app-ucenter/v1/roomAdmin/dismiss`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        uid: id,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

// `ps` is the page number for this endpoint, not the page size.
export async function getSilentUserList(
  page: number,
  auth: RoomAuth,
  context: RequestContext,
): Promise<SilentUserPage> {
  return request<SilentUserPage>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/GetSilentUserList`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        ps: `${page}`,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function searchUsers(
  search: string,
  context: RequestContext,
): Promise<SearchUser> {
  const query = new URLSearchParams({ search });
  return request<SearchUser>(
    BASE_URL,
    `/banned_service/v2/Silent/search_user?${query.toString()}`,
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );
}

export async function addSilentUser(
  id: string,
  time: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/AddSilentUser`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        tuid: id,
        mobile_app: "web",
        hour: time,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function deleteSilentUser(
  id: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/DelSilentUser`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        tuid: id,
        mobi_app: "web",
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function getRoomSilent(
  roomId: number,
  context: RequestContext,
): Promise<RoomSilent> {
  return request<RoomSilent>(
    BASE_URL,
    `/xlive/web-room/v1/banned/GetRoomSilent?room_id=${roomId}`,
    {
      headers: {
        Origin: BASE_URL,
      },
    },
    context,
  );
}

export async function setRoomSilent(
  type: RoomSilentType,
  level: number = 1,
  minute: number = 0,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-room/v1/banned/RoomSilent`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        type: type,
        level: String(level),
        minute: String(minute),
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function getBlockedWords(
  auth: RoomAuth,
  context: RequestContext,
): Promise<KeywordList> {
  return request<KeywordList>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/GetShieldKeywordList`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function addBlockedWords(
  keyword: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/AddShieldKeyword`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        keyword: keyword,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function deleteBlockedWords(
  keyword: string,
  auth: RoomAuth,
  context: RequestContext,
): Promise<void> {
  await request<object>(
    BASE_URL,
    `/xlive/web-ucenter/v1/banned/DelShieldKeyword`,
    {
      method: "POST",
      headers: {
        Origin: BASE_URL,
      },
      data: {
        room_id: `${auth.roomId}`,
        keyword: keyword,
        csrf_token: auth.csrf,
        csrf: auth.csrf,
        visit_id: "",
      },
    },
    context,
  );
}

export async function getContributionRank(
  uid: number,
  roomId: number,
  wbi: WbiKeys,
  context: RequestContext,
): Promise<ContributionRank> {
  const query = encWbi(
    {
      ruid: uid,
      room_id: roomId,
      page: 1,
      page_size: 100,
      type: "online_rank",
      switch: "contribution_rank",
      platform: "web",
      web_location: 444.8,
    },
    wbi.imgKey,
    wbi.subKey,
  );
  return request<ContributionRank>(
    BASE_URL,
    `/xlive/general-interface/v1/rank/queryContributionRank?${query}`,
    {
      headers: {
        origin: "https://live.bilibili.com",
        referer: "https://live.bilibili.com/",
      },
    },
    context,
  );
}
