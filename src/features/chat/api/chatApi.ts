import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  chatGroupSchema, chatMemberSchema, chatMessageSchema, chatPageSchema, chatUnreadSchema, chatUserSchema,
  type CreateGroupForm,
} from "../schemas/chatSchema";

export const listChatGroups = () => apiCall("GET", "/list_chat_groups", {}, z.array(chatGroupSchema));

export const listChatMessages = (groupId: number, beforeId: number | null) =>
  apiCall("GET", "/list_chat_messages", { groupId, beforeId, limit: 50 }, chatPageSchema);

export const sendChatMessage = (groupId: number, body: string, replyToId: number | null) =>
  apiCall("POST", "/send_chat_message", { groupId, body, replyToId }, chatMessageSchema);

export const editChatMessage = (messageId: number, body: string) =>
  apiCall("POST", "/edit_chat_message", { messageId, body }, chatMessageSchema);

export const deleteChatMessage = (messageId: number) =>
  apiCall("POST", "/delete_chat_message", { messageId }, chatMessageSchema);

export const markChatRead = (groupId: number, messageId: number) =>
  apiCall("POST", "/mark_chat_read", { groupId, messageId }, z.unknown().transform((): void => undefined));

export const chatUnreadCounts = () => apiCall("GET", "/chat_unread_counts", {}, z.array(chatUnreadSchema));

export const listChatMembers = (groupId: number) =>
  apiCall("GET", "/list_chat_members", { groupId }, z.array(chatMemberSchema));

export const listChatUsers = () => apiCall("GET", "/list_chat_users", {}, z.array(chatUserSchema));

export function createChatGroup(form: CreateGroupForm) {
  const input = {
    name: form.name.trim(),
    groupType: form.groupType,
    role: form.groupType === "role" ? form.role : null,
    wardId: form.groupType === "ward" ? form.wardId : null,
    memberIds: form.groupType === "role" ? [] : form.memberIds,
  };
  return apiCall("POST", "/create_chat_group", { input }, chatGroupSchema);
}

export const addChatMember = (groupId: number, userId: number) =>
  apiCall("POST", "/add_chat_member", { groupId, userId }, z.array(chatMemberSchema));

export const removeChatMember = (groupId: number, userId: number) =>
  apiCall("POST", "/remove_chat_member", { groupId, userId }, z.array(chatMemberSchema));
