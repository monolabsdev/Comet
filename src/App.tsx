import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Settings, TerminalSquare } from "lucide-react";
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  CommandShortcut,
} from "@/components/ui/command";
import type { CometCommand } from "@/types";

const LIMIT = 10;

function App() {
  const [query, setQuery] = useState("");
  const [commands, setCommands] = useState<CometCommand[]>([]);
  const [error, setError] = useState("");

  async function load(nextQuery = query) {
    try {
      const name = nextQuery.trim() ? "search_commands" : "get_commands";
      const args = nextQuery.trim() ? { query: nextQuery } : undefined;
      const result = await invoke<CometCommand[]>(name, args);
      setCommands(result.slice(0, LIMIT));
      setError("");
    } catch (err) {
      setError(String(err));
    }
  }

  useEffect(() => {
    document.documentElement.classList.add("dark");
    load("");
  }, []);

  useEffect(() => {
    const id = window.setTimeout(() => load(query), 35);
    return () => window.clearTimeout(id);
  }, [query]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") void invoke("hide_launcher");
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setQuery("");
      }
    }

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  async function run(command: CometCommand) {
    try {
      await invoke("run_command", { commandId: command.id });
      await invoke("hide_launcher");
      setQuery("");
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <main className="flex h-screen w-screen items-center justify-center bg-transparent">
      <Command shouldFilter={false} className="max-w-sm rounded-lg border">
        <CommandInput
          autoFocus
          value={query}
          onValueChange={setQuery}
          placeholder="Type a command or search..."
        />

        <CommandList>
          <CommandEmpty>{error || "No results found."}</CommandEmpty>
          <CommandGroup heading="Commands">
            {commands
              .filter((command) => command.kind === "internal")
              .map((command) => (
                <CommandItem
                  key={command.id}
                  value={command.id}
                  onSelect={() => run(command)}
                >
                  {command.id === "internal:settings" ? (
                    <Settings />
                  ) : (
                    <TerminalSquare />
                  )}
                  <span>{command.title}</span>
                  <CommandShortcut>⌘</CommandShortcut>
                </CommandItem>
              ))}
          </CommandGroup>
          <CommandSeparator />
          <CommandGroup heading={query.trim() ? "Results" : "Applications"}>
            {commands
              .filter((command) => command.kind === "app")
              .map((command) => (
              <CommandItem
                key={command.id}
                value={command.id}
                onSelect={() => run(command)}
              >
                <span className="flex size-4 items-center justify-center text-xs">
                  {command.title.slice(0, 1).toUpperCase()}
                </span>
                <span>{command.title}</span>
                <CommandShortcut>App</CommandShortcut>
              </CommandItem>
              ))}
          </CommandGroup>
        </CommandList>
      </Command>
    </main>
  );
}

export default App;
