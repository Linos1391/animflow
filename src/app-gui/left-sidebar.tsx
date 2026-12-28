import { Theme, useTheme } from "@/components/theme-provider";
import { Button } from "@/components/ui/button";
import {
	Sidebar,
	SidebarContent,
	SidebarFooter,
	SidebarMenu,
	SidebarMenuButton,
	useSidebar,
} from "@/components/ui/sidebar";
import { cn } from "cn";
import { ChevronsLeft, Moon, Sun, SunMoon, Upload } from "lucide-react";

export function LeftSidebarTrigger({
	className,
	onClick,
	...props
}: React.ComponentProps<typeof Button>) {
	const { state, toggleSidebar } = useSidebar();

	return (
		<Button
			data-sidebar="trigger"
			data-slot="sidebar-trigger"
			variant="outline"
			size="icon-lg"
			className={cn("z-10 absolute rounded-l-none", className)}
			onClick={(event) => {
				onClick?.(event);
				toggleSidebar();
			}}
			{...props}
		>
			{state == "expanded" ? <ChevronsLeft /> : <Upload />}
			<span className="sr-only">Toggle Upload Sidebar</span>
		</Button>
	);
}

type LeftSidebarProps = {
	onCloseProject: () => void;
};

function LeftSidebar({ onCloseProject }: LeftSidebarProps) {
	const { theme, setTheme } = useTheme();
	// Light -> Dark -> System
	function future_theme(): Theme {
		return theme === "light"
			? "dark"
			: theme === "dark"
				? "system"
				: "light";
	}

	return (
		<Sidebar side="left" className="flex">
			<SidebarContent></SidebarContent>
			<SidebarFooter>
				<SidebarMenu className="flex flex-row gap-2">
					<SidebarMenuButton
						className="w-fit grow"
						onClick={onCloseProject}
						render={<Button variant="outline" />}
					>
						Close Project
					</SidebarMenuButton>
					<SidebarMenuButton
						className="w-fit"
						onClick={() => {
							setTheme(future_theme()
							);
						}}
						aria-label={`Change theme to `}
						render={<Button />}
					>
						{theme === "light" ? (
							<Sun />
						) : theme === "dark" ? (
							<Moon />
						) : (
							<SunMoon />
						)}
					</SidebarMenuButton>
				</SidebarMenu>
			</SidebarFooter>
		</Sidebar>
	);
}
export default LeftSidebar;
