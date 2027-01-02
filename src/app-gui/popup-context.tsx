import React, {
	createContext,
	useCallback,
	useContext,
	useRef,
	useState,
} from "react";
import {
	Dialog,
	DialogContent,
	DialogDescription,
	DialogFooter,
	DialogHeader,
	DialogTitle,
} from "../components/ui/dialog";
import { Input } from "../components/ui/input";
import { Button } from "../components/ui/button";

type PopupType = "alert" | "confirm" | "prompt" | null;
type callbackType = (args?: unknown) => void;

type callPopupArgs = {
	type: PopupType;
	title?: string;
	description?: string;
	promptDefault?: string;
	positiveCallback?: callbackType;
	negativeCallback?: callbackType;
};

type PopupProviderState = {
	onCalled: boolean;
	callPopup: (args: callPopupArgs) => void;
};

const initialState: PopupProviderState = {
	onCalled: false,
	callPopup: () => {},
};

const PopupContext = createContext<PopupProviderState>(initialState);

type PopupProviderProps = {
	children: React.ReactNode;
};
const PopupProvider = ({ children }: PopupProviderProps) => {
	const [dialogTitle, setDialogTitle] = useState<string | undefined>(
		undefined,
	);
	const [dialogDescription, setDialogDescription] = useState<
		string | undefined
	>(undefined);
	const [dialogPrompt, setDialogPrompt] = useState<string | undefined>(
		undefined,
	);
	const [dialogPositiveCallback, setDialogPositiveCallback] = useState<
		callbackType | undefined
	>(undefined);
	const [dialogNegativeCallback, setDialogNegativeCallback] = useState<
		callbackType | undefined
	>(undefined);

	const cancelRef = useRef(null);

	const [popupType, setPopupType] = useState<PopupType>(null);
	const callPopup = useCallback(
		({ ...args }: callPopupArgs) => {
			setPopupType(args.type);
			setDialogPrompt(args.promptDefault);
			setDialogTitle(args.title);
			setDialogDescription(args.description);
			setDialogPositiveCallback(() => args.positiveCallback);
			setDialogNegativeCallback(() => args.negativeCallback);
		},
		[popupType],
	);

	const value: PopupProviderState = {
		onCalled: popupType !== null,
		callPopup: callPopup,
	};

	return (
		<PopupContext.Provider value={value}>
			<Dialog
				open={Boolean(popupType)}
				onOpenChange={(open) => {
					if (!open && popupType === "alert") {
						dialogPositiveCallback?.();
					}
				}}
			>
				{popupType && (
					<DialogContent
						showCloseButton={popupType === "alert"}
						onKeyDown={(e: React.KeyboardEvent) => {
							if (e.key === "Enter" && cancelRef.current !== document.activeElement) {
								e.preventDefault();
								setPopupType(null);
								dialogPositiveCallback?.(dialogPrompt);
							}
						}}
					>
						<DialogHeader>
							{dialogTitle && (
								<DialogTitle>{dialogTitle}</DialogTitle>
							)}
							{dialogDescription && (
								<DialogDescription>
									{dialogDescription}
								</DialogDescription>
							)}
						</DialogHeader>

						{popupType === "prompt" && (
							<Input
								autoFocus
								value={dialogPrompt ?? ""}
								onChange={(e) => {
									setDialogPrompt(e.target.value);
								}}
							/>
						)}

						{popupType !== "alert" && (
							<DialogFooter className="justify-end-safe">
								<Button
									ref={cancelRef}
									variant="secondary"
									onClick={() => {
										setPopupType(null);
										dialogNegativeCallback?.();
									}}
								>
									Cancel
								</Button>

								<Button
									autoFocus={popupType === "confirm"}
									onClick={() => {
										setPopupType(null);
										dialogPositiveCallback?.(dialogPrompt);
									}}
								>
									Confirm
								</Button>
							</DialogFooter>
						)}
					</DialogContent>
				)}
			</Dialog>
			{children}
		</PopupContext.Provider>
	);
};
export default PopupProvider;

export const usePopup = () => {
	const context = useContext(PopupContext);
	if (!context) {
		throw new Error("usePopup must be used with PopupProvider");
	}
	return context;
};
