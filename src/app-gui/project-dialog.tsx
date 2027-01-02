import {
	useCallback,
	useEffect,
	useLayoutEffect,
	useRef,
	useState,
} from "react";
import { Copy, Image, Pencil, Plus, Trash, X } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";

import { Button } from "@/components/ui/button";
import {
	Dialog,
	DialogContent,
	DialogHeader,
	DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Separator } from "@/components/ui/separator";
import { standard_invoke } from "@/lib/utils";
import {
	ContextMenu,
	ContextMenuContent,
	ContextMenuItem,
	ContextMenuTrigger,
} from "@/components/ui/context-menu";
import { usePopup } from "./popup-context";

type ProjectDialogProps = {
	open: boolean;
	setOpen: React.Dispatch<React.SetStateAction<boolean>>;
};

function ProjectDialog({ open, setOpen }: ProjectDialogProps) {
	const [projects, setProjects] = useState<Record<string, string | null>>({});
	const [onCreate, setOnCreate] = useState<boolean>(false);
	const [onCreateProject, setOnCreateProject] = useState<string | null>(null);
	const [onRename, setOnRename] = useState<string | null>(null);
	const [onRenameDest, setOnRenameDest] = useState<string | null>(null);
	const createInputRef = useRef<HTMLInputElement>(null);
	const renameInputRef = useRef<HTMLInputElement>(null);

	const { callPopup } = usePopup();

	const recheckProjects = useCallback(async () => {
		const updatedProjects =
			await standard_invoke<Record<string, string | null>>(
				"get_projects",
			);
		if (updatedProjects) {
			setProjects(updatedProjects);
		}
	}, []);

	useLayoutEffect(() => {
		if (onCreate) {
			createInputRef.current?.focus();
		}
	}, [onCreate]);

	useLayoutEffect(() => {
		if (onRename) {
			renameInputRef.current?.focus();
		}
	}, [onRename]);

	useEffect(() => {
		// Only when initial start and when done creating new.
		if (!onCreate || onRename === null) {
			void recheckProjects();
		}
	}, [onCreate, onRename, recheckProjects]);

	return (
		<Dialog open={open}>
			<DialogContent
				showCloseButton={false}
				className="h-[85vh] max-h-[90vh] w-[90vw] overflow-y-auto sm:max-w-none lg:max-w-2/3 content-start"
			>
				<DialogHeader>
					<DialogTitle className="text-center text-lg">
						Your Projects
					</DialogTitle>
					<Separator />
				</DialogHeader>

				<div className="grid gap-4 grid-cols-3 sm:grid-cols-4 lg:grid-cols-6">
					{Object.entries(projects).map(
						([projectName, thumbnailPath]) => (
							<div
								className="w-full max-w-30 min-w-15 justify-self-center"
								key={projectName}
							>
								<ContextMenu disabled={Boolean(onRename)}>
									<ContextMenuTrigger
										render={
											<Button
												variant="secondary"
												aria-label={`Open project ${projectName}`}
												className="aspect-square h-auto w-full p-0 overflow-hidden"
												disabled={
													onCreate ||
													(Boolean(onRename) &&
														projectName !==
															onRename)
												}
												onClick={async () => {
													if (!onRename) {
														await standard_invoke(
															"open_project",
															{
																projectName:
																	projectName,
															},
														);
														setOpen(false);
													}
												}}
											>
												{thumbnailPath ? (
													<img
														className="inset-0 h-full w-full object-cover opacity-100 hover:opacity-75 transition duration-300 ease-in-out"
														src={convertFileSrc(
															thumbnailPath,
														)}
														alt={projectName}
													></img>
												) : (
													<Image className="size-1/2" />
												)}
											</Button>
										}
									/>
									<ContextMenuContent
										finalFocus={
											onRename
												? renameInputRef
												: undefined
										}
									>
										<ContextMenuItem
											onClick={() => {
												setOnRename(projectName);
											}}
										>
											<Pencil />
											Rename
										</ContextMenuItem>
										<ContextMenuItem
											onClick={async () => {
												await standard_invoke(
													"duplicate_project",
													{
														projectName:
															projectName,
													},
												);
												await recheckProjects();
											}}
										>
											<Copy />
											Duplicate
										</ContextMenuItem>
										<ContextMenuItem
											variant="destructive"
											onClick={async () => {
												callPopup({
													type: "confirm",
													title: `Remove project ${projectName}?`,
													description:
														"This action cannot be revert.",
													positiveCallback:
														async () => {
															await standard_invoke(
																"remove_project",
																{
																	projectName:
																		projectName,
																},
															);
															await recheckProjects();
														},
												});
											}}
										>
											<Trash />
											Remove
										</ContextMenuItem>
									</ContextMenuContent>
								</ContextMenu>
								{onRename && onRename === projectName ? (
									<form
										onSubmit={async (e) => {
											e.preventDefault();

											await standard_invoke(
												"rename_project",
												{
													projectName: onRename,
													destName: onRenameDest,
												},
											);

											setOnRenameDest(null);
											setOnRename(null);
										}}
									>
										<div className="w-full flex gap-1">
											<Input
												ref={renameInputRef}
												type="text"
												className="block w-full text-sm font-medium mt-1 h-5 rounded-sm"
												aria-label="Input project name"
												onChange={(e) => {
													setOnRenameDest(
														e.target.value,
													);
												}}
											/>
											<Button
												className="mt-1 w-5 h-5 rounded-sm"
												variant="destructive"
												aria-label="Cancel rename project name"
												onClick={() => {
													setOnRename(null);
												}}
												disabled={Boolean(onCreate)}
											>
												<X />
											</Button>
										</div>
									</form>
								) : (
									<span className="block w-full line-clamp-2 text-center text-sm font-medium mt-1">
										{projectName}
									</span>
								)}
							</div>
						),
					)}

					{onCreate ? (
						<div className="w-full max-w-30 min-w-15 justify-self-center">
							<form
								onSubmit={async (e) => {
									e.preventDefault();

									let valid_project =
										await standard_invoke<string>(
											"get_valid_project",
											{
												projectName:
													onCreateProject ??
													"untitled",
											},
										);
									if (valid_project) {
										await standard_invoke(
											"create_project",
											{ projectName: valid_project },
										);
										setOpen(false);
									}

									setOnCreateProject(null);
									setOnCreate(false);
								}}
							>
								<div className="aspect-square h-auto w-full rounded-lg content-center justify-items-center bg-muted">
									<Image className="size-1/2" />
								</div>
								<div className="w-full flex gap-1">
									<Input
										ref={createInputRef}
										type="text"
										className="block w-full text-sm font-medium mt-1 h-5 rounded-sm"
										aria-label="Input project name"
										onChange={(e) => {
											setOnCreateProject(e.target.value);
										}}
									/>
									<Button
										className="mt-1 w-5 h-5 rounded-sm"
										variant="destructive"
										aria-label="Cancel creating project name"
										onClick={() => {
											setOnCreate(false);
										}}
										disabled={Boolean(onRename)}
									>
										<X />
									</Button>
								</div>
							</form>
						</div>
					) : (
						<div className="w-full max-w-30 min-w-15 justify-self-center">
							<Button
								onClick={() => {
									setOnCreate(true);
								}}
								disabled={Boolean(onRename)}
								aria-label="Create new project"
								variant="outline"
								className="aspect-square h-auto w-full rounded-lg p-0 ring-2 ring-inset bg-transparent! hover:bg-accent! focus-visible:bg-accent! focus-visible:[--tw-ring-inset:] focus-visible:ring-offset-2"
							>
								<Plus className="size-1/2" />
							</Button>
							<span className="block w-full line-clamp-2 text-center text-sm font-medium mt-1">
								Create New
							</span>
						</div>
					)}
				</div>
			</DialogContent>
		</Dialog>
	);
}
export default ProjectDialog;
