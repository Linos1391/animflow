import React, { useLayoutEffect, useRef, useState } from "react";
import * as Blockly from "blockly";
import DarkTheme from "@blockly/theme-dark";
import "@blockly/toolbox-search";

import {
	Dialog,
	DialogContent,
	DialogFooter,
	DialogHeader,
	DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { standard_invoke } from "@/lib/utils";
import { getSystemTheme, useTheme } from "@/components/theme-provider";

const TOOLBOX_SCALE: number = 0.85;
const TOOLBOX = {
	kind: "categoryToolbox",
	contents: [
		{
			kind: "search",
			name: "Search",
			contents: [],
			cssConfig: {
				container: "w-full",
			}
		},

		{
			kind: "category",
			name: "Core",
			colour: "%{BKY_COLOUR_HUE}", // We don't use color so here we are.
			contents: [],
		},
		{
			kind: "category",
			name: "Logic",
			colour: "%{BKY_LOGIC_HUE}",
			contents: [
				{ kind: "block", type: "controls_if" },
				{ kind: "block", type: "logic_compare" },
				{ kind: "block", type: "logic_operation" },
				{ kind: "block", type: "logic_negate" },
				{ kind: "block", type: "logic_boolean" },
				{ kind: "block", type: "logic_null" },
				{ kind: "block", type: "logic_ternary" },
			],
		},
		{
			kind: "category",
			name: "Loops",
			colour: "%{BKY_LOOPS_HUE}",
			contents: [
				{
					kind: "block",
					type: "controls_repeat_ext",
					inputs: {
						TIMES: {
							shadow: {
								type: "math_number",
								fields: { NUM: 10 },
							},
						},
					},
				},
				{ kind: "block", type: "controls_whileUntil" },
				{
					kind: "block",
					type: "controls_for",
					inputs: {
						FROM: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
						TO: {
							shadow: {
								type: "math_number",
								fields: { NUM: 10 },
							},
						},
						BY: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
					},
				},
				{ kind: "block", type: "controls_forEach" },
				{ kind: "block", type: "controls_flow_statements" },
			],
		},
		{
			kind: "category",
			name: "Math",
			colour: "%{BKY_MATH_HUE}",
			contents: [
				{ kind: "block", type: "math_number", fields: { NUM: 1391 } },
				{
					kind: "block",
					type: "math_arithmetic",
					inputs: {
						A: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
						B: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
					},
				},
				{
					kind: "block",
					type: "math_single",
					inputs: {
						NUM: {
							shadow: { type: "math_number", fields: { NUM: 9 } },
						},
					},
				},
				{
					kind: "block",
					type: "math_trig",
					inputs: {
						NUM: {
							shadow: {
								type: "math_number",
								fields: { NUM: 45 },
							},
						},
					},
				},
				{ kind: "block", type: "math_constant" },
				{
					kind: "block",
					type: "math_number_property",
					inputs: {
						NUMBER_TO_CHECK: {
							shadow: { type: "math_number", fields: { NUM: 0 } },
						},
					},
				},
				{
					kind: "block",
					type: "math_round",
					inputs: {
						NUM: {
							shadow: {
								type: "math_number",
								fields: { NUM: 3.1 },
							},
						},
					},
				},
				{ kind: "block", type: "math_on_list" },
				{
					kind: "block",
					type: "math_modulo",
					inputs: {
						DIVIDEND: {
							shadow: {
								type: "math_number",
								fields: { NUM: 64 },
							},
						},
						DIVISOR: {
							shadow: {
								type: "math_number",
								fields: { NUM: 10 },
							},
						},
					},
				},
				{
					kind: "block",
					type: "math_constrain",
					inputs: {
						VALUE: {
							shadow: {
								type: "math_number",
								fields: { NUM: 50 },
							},
						},
						LOW: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
						HIGH: {
							shadow: {
								type: "math_number",
								fields: { NUM: 100 },
							},
						},
					},
				},
				{
					kind: "block",
					type: "math_random_int",
					inputs: {
						FROM: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
						TO: {
							shadow: {
								type: "math_number",
								fields: { NUM: 100 },
							},
						},
					},
				},
				{ kind: "block", type: "math_random_float" },
				{
					kind: "block",
					type: "math_atan2",
					inputs: {
						X: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
						Y: {
							shadow: { type: "math_number", fields: { NUM: 1 } },
						},
					},
				},
			],
		},
		{
			kind: "category",
			name: "Lists",
			colour: "%{BKY_LISTS_HUE}",
			contents: [
				{
					kind: "block",
					type: "lists_create_with",
					extraState: { itemCount: 0 },
				},
				{
					kind: "block",
					type: "lists_repeat",
					inputs: {
						NUM: {
							shadow: { type: "math_number", fields: { NUM: 5 } },
						},
					},
				},
				{ kind: "block", type: "lists_length" },
				{ kind: "block", type: "lists_isEmpty" },
				{
					kind: "block",
					type: "lists_indexOf",
					inputs: {
						VALUE: {
							block: {
								type: "variables_get",
								fields: { VAR: "list" },
							},
						},
					},
				},
				{
					kind: "block",
					type: "lists_getIndex",
					inputs: {
						VALUE: {
							block: {
								type: "variables_get",
								fields: { VAR: "list" },
							},
						},
					},
				},
				{
					kind: "block",
					type: "lists_setIndex",
					inputs: {
						LIST: {
							block: {
								type: "variables_get",
								fields: { VAR: "list" },
							},
						},
					},
				},
				{
					kind: "block",
					type: "lists_getSublist",
					inputs: {
						LIST: {
							block: {
								type: "variables_get",
								fields: { VAR: "list" },
							},
						},
					},
				},
				{
					kind: "block",
					type: "lists_split",
					inputs: {
						DELIM: {
							shadow: { type: "text", fields: { TEXT: "," } },
						},
					},
				},
				{ kind: "block", type: "lists_sort" },
				{ kind: "block", type: "lists_reverse" },
			],
		},
		{
			kind: "category",
			name: "Variables",
			colour: "%{BKY_VARIABLES_HUE}",
			custom: "VARIABLE",
		},
		{
			kind: "category",
			name: "Functions",
			colour: "%{BKY_PROCEDURES_HUE}",
			custom: "PROCEDURE",
		},
	],
};

type DialogType = "alert" | "confirm" | "prompt" | null;

type BlocklyEditorProps = {
	current: boolean;
};

function BlocklyEditor({ current }: BlocklyEditorProps) {
	const blocklyRef = useRef<HTMLDivElement | null>(null);
	const workspaceRef = useRef<Blockly.WorkspaceSvg | null>(null);

	const { theme } = useTheme();
	let actualTheme = theme === "system" ? getSystemTheme() : theme;

	const [dialogType, setDialogType] = useState<DialogType>(null);
	const [dialogOpen, setDialogOpen] = useState<boolean>(false);
	const [dialogMessage, setDialogMessage] = useState<string | null>(null);
	const [dialogValue, setDialogValue] = useState<string | null>(null);
	const [dialogCallback, setDialogCallback] = useState<
		((result?: boolean | string | null) => void) | null
	>(null);

	function onDialog(
		type: DialogType,
		message?: string,
		defaultValue?: string,
		callback?: (result?: boolean | string | null) => void,
	) {
		setDialogType(type);
		setDialogMessage(message ?? null);
		setDialogValue(defaultValue ?? null);
		setDialogCallback(() => callback ?? null);

		setDialogOpen(type != null);
	}

	useLayoutEffect(() => {
		if (!blocklyRef.current) {
			return;
		}

		const workspace = Blockly.inject(blocklyRef.current, {
			toolbox: TOOLBOX,
			toolboxPosition: "end",
			horizontalLayout: true,
			renderer: "zelos",
			comments: true,
			grid: {
				spacing: 20,
				length: 3,
				snap: true,
			},
			theme: actualTheme === "light" ? Blockly.Themes.Zelos : DarkTheme,
			move: {
				scrollbars: true,
				drag: true,
				wheel: false,
			},
			zoom: {
				wheel: true,
				startScale: 1.0,
				maxScale: 3,
				minScale: 0.3,
				pinch: true,
			},
			trashcan: true,
		});

		async function onWorkspaceChange(event: Blockly.Events.Abstract) {
			if (
				event.isUiEvent ||
				event.type === Blockly.Events.FINISHED_LOADING ||
				event.type === Blockly.Events.BLOCK_DRAG ||
				event.type === Blockly.Events.COMMENT_DRAG ||
				event.type === Blockly.Events.BLOCK_FIELD_INTERMEDIATE_CHANGE
			) {
				return;
			}

			const jsonData = Blockly.serialization.workspaces.save(workspace);

			await standard_invoke("update_workspace_json", {
				jsonData: jsonData,
			});
		}
		workspace.addChangeListener(onWorkspaceChange);

		workspaceRef.current = workspace;

		const resizeObserver = new ResizeObserver(() => {
			Blockly.svgResize(workspace);
		});
		resizeObserver.observe(blocklyRef.current);

		// Make the toolbox stay at scale.
		const flyout = workspace.getFlyout() as Blockly.Flyout | null;
		if (flyout) {
			flyout.getFlyoutScale = () => TOOLBOX_SCALE;
			flyout.reflow();
		}

		Blockly.dialog.setAlert((message, callback?) => {
			onDialog("alert", message, undefined, callback);
		});
		Blockly.dialog.setConfirm((message, callback?) => {
			onDialog("confirm", message, undefined, (result) => {
				callback?.(result as boolean);
			});
		});
		Blockly.dialog.setPrompt((message, defaultValue, callback?) => {
			onDialog("prompt", message, defaultValue, (result) => {
				callback?.(result as string | null);
			});
		});
		Blockly.Toast.show = (_, options) => {
			toast.add({
				type: "info",
				description: options.message,
			});
		};

		async function loadWorkspace() {
			let workspace_data = await standard_invoke<object>(
				"load_workspace_json",
			);
			if (workspace_data) {
				Blockly.Events.disable();
				Blockly.serialization.workspaces.load(
					workspace_data,
					workspace,
				);
				Blockly.Events.enable();
			}
		}
		if (current) {
			loadWorkspace();
		}

		return () => {
			resizeObserver.disconnect();
			workspace.removeChangeListener(onWorkspaceChange);
			workspace.dispose();
			workspaceRef.current = null;
		};
	}, [current, actualTheme]);

	return (
		<Dialog open={dialogOpen}>
			{dialogType && (
				<DialogContent
					showCloseButton={dialogType === "alert"}
					onKeyDown={(e: React.KeyboardEvent) => {
						if (e.key === "Enter") {
							e.preventDefault();
							onDialog(null);
							dialogType === "alert"
								? dialogCallback?.()
								: dialogCallback?.(
										dialogType === "confirm"
											? true
											: (dialogValue ?? ""),
									);
						}
					}}
				>
					<DialogHeader>
						<DialogTitle>{dialogMessage}</DialogTitle>
					</DialogHeader>

					{dialogType === "prompt" && (
						<Input
							autoFocus
							value={dialogValue ?? ""}
							onChange={(e) => {
								setDialogValue(e.target.value);
							}}
						/>
					)}

					{dialogType !== "alert" && (
						<DialogFooter className="justify-end-safe">
							<Button
								variant="secondary"
								onClick={() => {
									onDialog(null);
									dialogCallback?.(
										dialogType === "confirm" ? false : null,
									);
								}}
							>
								Cancel
							</Button>

							<Button
								autoFocus={dialogType === "confirm"}
								onClick={() => {
									onDialog(null);
									dialogCallback?.(
										dialogType === "confirm"
											? true
											: (dialogValue ?? ""),
									);
								}}
							>
								Confirm
							</Button>
						</DialogFooter>
					)}
				</DialogContent>
			)}
			<div
				ref={blocklyRef}
				className="h-full w-full [&_.blocklyMainBackground]:stroke-none!"
			/>
		</Dialog>
	);
}
export default BlocklyEditor;
