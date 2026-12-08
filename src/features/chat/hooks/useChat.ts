import { useInfiniteQuery, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import * as api from "../api/chatApi";
import type { CreateGroupForm } from "../schemas/chatSchema";

export const chatKeys = {
  all: ["chat"] as const,
  groups: () => [...chatKeys.all, "groups"] as const,
  thread: (groupId: number) => [...chatKeys.all, "thread", groupId] as const,
  members: (groupId: number) => [...chatKeys.all, "members", groupId] as const,
  users: () => [...chatKeys.all, "users"] as const,
};

/** The group rail; SSE chat events invalidate it, polling is the fallback. */
export function useChatGroups(enabled = true) {
  return useQuery({ queryKey: chatKeys.groups(), queryFn: api.listChatGroups, refetchInterval: 30_000, enabled });
}

/** Total unread across my groups (sidebar badge). Never part of the bell count. */
export function useChatUnreadTotal(enabled: boolean): number {
  const groups = useChatGroups(enabled);
  return (groups.data ?? []).reduce((sum, group) => sum + group.unreadCount, 0);
}

/** Pages newest-first; each page is oldest-first inside. Next page = older. */
export function useChatThread(groupId: number | null) {
  return useInfiniteQuery({
    queryKey: chatKeys.thread(groupId ?? 0),
    queryFn: ({ pageParam }) => api.listChatMessages(groupId ?? 0, pageParam),
    initialPageParam: null as number | null,
    getNextPageParam: (last) => (last.hasMore && last.messages.length > 0 ? last.messages[0].id : undefined),
    enabled: groupId !== null,
  });
}

export function useChatMembers(groupId: number | null) {
  return useQuery({
    queryKey: chatKeys.members(groupId ?? 0),
    queryFn: () => api.listChatMembers(groupId ?? 0),
    enabled: groupId !== null,
  });
}

export function useChatUsers(enabled: boolean) {
  return useQuery({ queryKey: chatKeys.users(), queryFn: api.listChatUsers, enabled, staleTime: 60_000 });
}

function useChatMutation<Args, Result>(run: (args: Args) => Promise<Result>, success?: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: chatKeys.all });
      if (success) toast.success(success);
    },
    onError: (error) => toast.error(error.message),
  });
}

export const useSendMessage = () =>
  useChatMutation(({ groupId, body, replyToId }: { groupId: number; body: string; replyToId: number | null }) =>
    api.sendChatMessage(groupId, body, replyToId),
  );

export const useEditMessage = () =>
  useChatMutation(({ id, body }: { id: number; body: string }) => api.editChatMessage(id, body));

export const useDeleteMessage = () => useChatMutation((id: number) => api.deleteChatMessage(id));

export function useMarkRead() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ groupId, messageId }: { groupId: number; messageId: number }) => api.markChatRead(groupId, messageId),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: chatKeys.groups() }),
    // A failed read mark only leaves the badge up; the next open retries.
    onError: (error) => console.warn("chat read mark failed", error),
  });
}

export const useCreateGroup = () => useChatMutation((form: CreateGroupForm) => api.createChatGroup(form), "Group created");

export const useAddMember = () =>
  useChatMutation(({ groupId, userId }: { groupId: number; userId: number }) => api.addChatMember(groupId, userId), "Member added");

export const useRemoveMember = () =>
  useChatMutation(({ groupId, userId }: { groupId: number; userId: number }) => api.removeChatMember(groupId, userId), "Member removed");
