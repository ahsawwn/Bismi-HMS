import { z } from "zod";

/** UTC `YYYY-MM-DD HH:MM:SS` from SQLite. */
const stamp = z.string();

export const chatMessageSchema = z.object({
  id: z.number(),
  groupId: z.number(),
  senderId: z.number(),
  senderName: z.string(),
  body: z.string(),
  replyToId: z.number().nullable(),
  replyToSenderName: z.string().nullable(),
  replyToBody: z.string().nullable(),
  replyToDeleted: z.boolean(),
  createdAt: stamp,
  editedAt: stamp.nullable(),
  deletedAt: stamp.nullable(),
});
export type ChatMessage = z.infer<typeof chatMessageSchema>;

export const chatPageSchema = z.object({ messages: z.array(chatMessageSchema), hasMore: z.boolean() });
export type ChatPage = z.infer<typeof chatPageSchema>;

export const chatGroupSchema = z.object({
  id: z.number(),
  name: z.string(),
  description: z.string().nullable(),
  groupType: z.string(),
  role: z.string().nullable(),
  wardId: z.number().nullable(),
  createdBy: z.number().nullable(),
  memberCount: z.number(),
  unreadCount: z.number(),
  lastMessageId: z.number().nullable(),
  lastMessageAt: stamp.nullable(),
  lastMessagePreview: z.string().nullable(),
  lastSenderName: z.string().nullable(),
  canManage: z.boolean(),
});
export type ChatGroup = z.infer<typeof chatGroupSchema>;

export const chatMemberSchema = z.object({
  userId: z.number(),
  fullName: z.string(),
  role: z.string(),
  roleLabel: z.string(),
});
export type ChatMember = z.infer<typeof chatMemberSchema>;

export const chatUserSchema = z.object({ id: z.number(), fullName: z.string(), role: z.string(), roleLabel: z.string() });
export type ChatUser = z.infer<typeof chatUserSchema>;

export const chatUnreadSchema = z.object({ groupId: z.number(), unreadCount: z.number() });

/** SSE `chat_message` (one per member except the sender). */
export const chatEventSchema = z.object({
  type: z.literal("chat_message"),
  groupId: z.number(),
  groupName: z.string(),
  messageId: z.number(),
  senderName: z.string(),
  bodyPreview: z.string(),
});

export const createGroupFormSchema = z.object({
  name: z.string().trim().min(1, "Name the group").max(60, "At most 60 characters"),
  groupType: z.enum(["custom", "role", "ward"]),
  role: z.string().nullable(),
  wardId: z.number().nullable(),
  memberIds: z.array(z.number()),
});
export type CreateGroupForm = z.infer<typeof createGroupFormSchema>;
