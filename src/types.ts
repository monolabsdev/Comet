export type CommandKind = "app" | "internal";

export type CometCommand = {
  id: string;
  title: string;
  subtitle?: string;
  icon?: string;
  kind: CommandKind;
  categories: string[];
};
