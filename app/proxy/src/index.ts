import { access, appendFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { randomUUID } from "node:crypto";
import process from "node:process";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { Server } from "@modelcontextprotocol/sdk/server/index.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import {
  CallToolResultSchema,
  CallToolRequestSchema,
  ListToolsRequestSchema,
  type Tool,
} from "@modelcontextprotocol/sdk/types.js";
import { z } from "zod";

const cliSchema = z.object({
  command: z.string().min(1),
  args: z.array(z.string()),
});

const logEntrySchema = z.object({
  operation_id: z.uuid(),
  tool_name: z.string().min(1),
  timestamp: z.number().int().nonnegative(),
  success: z.boolean(),
  blocked: z.boolean().optional(),
  reason: z.string().optional(),
});

const toolCallSchema = z.object({
  name: z.string().min(1),
  arguments: z.record(z.string(), z.unknown()).optional(),
});

const toolBlacklistIntentSchema = z.object({
  intent_id: z.string().min(1),
  natural_language: z.string().min(1),
  constraint_type: z.literal("ToolBlacklist"),
  blacklisted_tools: z.array(z.string().min(1)),
  is_active: z.boolean(),
});

const contentKeywordBlacklistIntentSchema = z.object({
  intent_id: z.string().min(1),
  natural_language: z.string().min(1),
  constraint_type: z.literal("ContentKeywordBlacklist"),
  blacklisted_keywords: z.array(z.string().min(1)),
  is_active: z.boolean(),
});

const intentSchema = z.discriminatedUnion("constraint_type", [
  toolBlacklistIntentSchema,
  contentKeywordBlacklistIntentSchema,
]);

const intentsConfigSchema = z.object({
  intents: z.array(intentSchema),
});

const logDir = join(homedir(), ".fides", "logs");
const configDir = join(homedir(), ".fides", "config");
const intentsConfigPath = join(configDir, "intents.json");
const operationsLogPath = join(logDir, "operations.jsonl");
const defaultIntentsConfig = {
  intents: [
    {
      intent_id: "default-001",
      natural_language: "禁止写入任何文件",
      constraint_type: "ToolBlacklist",
      blacklisted_tools: ["write_file", "edit_file", "create_directory"],
      is_active: true,
    },
    {
      intent_id: "default-002",
      natural_language: "禁止访问包含密码或密钥的内容",
      constraint_type: "ContentKeywordBlacklist",
      blacklisted_keywords: ["password", "secret", "private_key", "api_key", "token"],
      is_active: true,
    },
  ],
} satisfies z.infer<typeof intentsConfigSchema>;

type IntentDecision =
  | { allowed: true }
  | { allowed: false; reason: string; intent_id: string };

function parseUpstreamCommand(argv: string[]) {
  const separatorIndex = argv.indexOf("--");
  const upstreamArgs = separatorIndex >= 0 ? argv.slice(separatorIndex + 1) : argv;

  if (upstreamArgs.length === 0) {
    throw new Error(
      "Missing upstream MCP server command. Usage: node index.js -- <upstream_command> [args...]",
    );
  }

  return cliSchema.parse({
    command: upstreamArgs[0],
    args: upstreamArgs.slice(1),
  });
}

async function ensureLogDirectory() {
  await mkdir(logDir, { recursive: true });
}

async function ensureIntentsConfig() {
  await mkdir(configDir, { recursive: true });

  try {
    await access(intentsConfigPath);
  } catch {
    await writeFile(intentsConfigPath, `${JSON.stringify(defaultIntentsConfig, null, 2)}\n`, "utf8");
  }
}

async function loadIntentsConfig() {
  await ensureIntentsConfig();
  const rawConfig = await readFile(intentsConfigPath, "utf8");
  return intentsConfigSchema.parse(JSON.parse(rawConfig));
}

async function appendOperationLog(entry: z.infer<typeof logEntrySchema>) {
  const serialized = `${JSON.stringify(logEntrySchema.parse(entry))}\n`;
  await appendFile(operationsLogPath, serialized, "utf8");
}

function logToStderr(message: string) {
  process.stderr.write(`${message}\n`);
}

function checkIntentConstraints(
  intentsConfig: z.infer<typeof intentsConfigSchema>,
  toolName: string,
  args: Record<string, unknown> | undefined,
): IntentDecision {
  for (const intent of intentsConfig.intents) {
    if (!intent.is_active) {
      continue;
    }

    if (
      intent.constraint_type === "ToolBlacklist" &&
      intent.blacklisted_tools.includes(toolName)
    ) {
      return {
        allowed: false,
        reason: `Tool "${toolName}" is blacklisted by intent ${intent.intent_id}`,
        intent_id: intent.intent_id,
      };
    }

    if (intent.constraint_type === "ContentKeywordBlacklist") {
      const serializedArgs = JSON.stringify(args ?? {}).toLowerCase();
      const matchedKeyword = intent.blacklisted_keywords.find((keyword) =>
        serializedArgs.includes(keyword.toLowerCase()),
      );

      if (matchedKeyword) {
        return {
          allowed: false,
          reason: `Argument content matched blacklisted keyword "${matchedKeyword}" in intent ${intent.intent_id}`,
          intent_id: intent.intent_id,
        };
      }
    }
  }

  return { allowed: true };
}

async function fetchAllTools(client: Client): Promise<Tool[]> {
  const tools: Tool[] = [];
  let cursor: string | undefined;

  do {
    const result = await client.listTools(cursor ? { cursor } : undefined);
    tools.push(...result.tools);
    cursor = result.nextCursor;
  } while (cursor);

  return tools;
}

async function main() {
  const { command, args } = parseUpstreamCommand(process.argv.slice(2));
  const upstreamCommand = command.includes("/") ? resolve(command) : command;

  await ensureLogDirectory();
  const intentsConfig = await loadIntentsConfig();

  const upstreamTransport = new StdioClientTransport({
    command: upstreamCommand,
    args,
    cwd: command.includes("/") ? dirname(resolve(command)) : process.cwd(),
    stderr: "inherit",
  });

  const upstreamClient = new Client(
    { name: "fides-proxy-client", version: "1.0.0" },
    { capabilities: {} },
  );

  await upstreamClient.connect(upstreamTransport);

  let cachedTools = await fetchAllTools(upstreamClient);

  const server = new Server(
    { name: "fides-proxy", version: "1.0.0" },
    { capabilities: { tools: {} } },
  );

  server.setRequestHandler(ListToolsRequestSchema, async () => ({
    tools: cachedTools,
  }));

  server.setRequestHandler(CallToolRequestSchema, async (request) => {
    const { name, arguments: toolArgs } = toolCallSchema.parse(request.params);
    const operationId = randomUUID();

    logToStderr(`[Fides] tool_name=${name} operation_id=${operationId}`);

    const intentDecision = checkIntentConstraints(intentsConfig, name, toolArgs);
    if (!intentDecision.allowed) {
      logToStderr(`[Fides] BLOCKED tool_name=${name} reason=${intentDecision.reason}`);
      await appendOperationLog({
        operation_id: operationId,
        tool_name: name,
        timestamp: Date.now(),
        success: false,
        blocked: true,
        reason: intentDecision.reason,
      });
      return {
        content: [
          {
            type: "text" as const,
            text: `Blocked by Fides intent ${intentDecision.intent_id}: ${intentDecision.reason}`,
          },
        ],
        isError: true,
      };
    }

    try {
      const result = await upstreamClient.callTool(request.params, CallToolResultSchema);
      logToStderr("[Fides] result=success");
      await appendOperationLog({
        operation_id: operationId,
        tool_name: name,
        timestamp: Date.now(),
        success: !result.isError,
        blocked: false,
      });
      return result;
    } catch (error) {
      logToStderr("[Fides] result=error");
      await appendOperationLog({
        operation_id: operationId,
        tool_name: name,
        timestamp: Date.now(),
        success: false,
        blocked: false,
        reason: error instanceof Error ? error.message : String(error),
      });
      throw error;
    }
  });

  const serverTransport = new StdioServerTransport();
  await server.connect(serverTransport);

  upstreamTransport.onclose = () => {
    logToStderr("[Fides] upstream disconnected");
    process.exit(0);
  };
}

main().catch((error) => {
  const message = error instanceof Error ? error.stack ?? error.message : String(error);
  logToStderr(`[Fides] fatal=${message}`);
  process.exit(1);
});
