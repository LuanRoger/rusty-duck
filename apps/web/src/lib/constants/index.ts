import type { CommandInfo } from "../../types/command";

export const BANG_PREFIX_REGEX = /^!/;
export const BANG_SEARCH_THRESHOLD = 0.3;
export const BANG_SEARCH_RESULT_LIMIT = 50;
export const BANG_SEARCH_DEBOUNCE_MS = 120;

export const COMMAND_PREFIX = ":";
export const COMMANDS: CommandInfo[] = [
  {
    name: "Generate UUID v7",
    description: "Generates a UUID v7",
    trigger: "uuid"
  }
]
