<script lang="ts">
import type { ResolveViewProperties } from "@sdui/a2ui-svelte/authoring";
import {
  ArrowLeft,
  ArrowRight,
  Bell,
  BellOff,
  Calendar,
  CalendarDays,
  Camera,
  Check,
  CircleAlert,
  CircleHelp,
  CircleUser,
  CreditCard,
  Download,
  Ellipsis,
  EllipsisVertical,
  Eye,
  EyeOff,
  FastForward,
  Folder,
  Heart,
  HeartOff,
  House,
  Image as ImageIcon,
  Info,
  Lock,
  LockOpen,
  Mail,
  MapPin,
  Menu,
  Paperclip,
  Pause,
  Pencil,
  Phone,
  Play,
  Plus,
  Printer,
  RefreshCw,
  Rewind,
  Search,
  Send,
  Settings,
  Share2,
  ShoppingCart,
  SkipBack,
  SkipForward,
  Square,
  Star,
  StarHalf,
  StarOff,
  Trash2,
  TriangleAlert,
  Upload,
  User,
  Volume,
  Volume1,
  Volume2,
  VolumeX,
  X,
} from "@lucide/svelte";
import type { z } from "zod";
import type { iconSchema } from "./icon.js";
import {
  commonAttributes,
  hasAttributeValue,
  type SharedViewProps,
} from "../accessibility.js";
import { weightClasses } from "../layout.js";

type Props = ResolveViewProperties<z.output<typeof iconSchema>> & SharedViewProps;
let { name, weight, accessibility }: Props = $props();

const iconComponents = {
  accountCircle: CircleUser,
  add: Plus,
  arrowBack: ArrowLeft,
  arrowForward: ArrowRight,
  attachFile: Paperclip,
  calendarToday: Calendar,
  call: Phone,
  camera: Camera,
  check: Check,
  close: X,
  delete: Trash2,
  download: Download,
  edit: Pencil,
  event: CalendarDays,
  error: CircleAlert,
  fastForward: FastForward,
  favorite: Heart,
  favoriteOff: HeartOff,
  folder: Folder,
  help: CircleHelp,
  home: House,
  info: Info,
  locationOn: MapPin,
  lock: Lock,
  lockOpen: LockOpen,
  mail: Mail,
  menu: Menu,
  moreVert: EllipsisVertical,
  moreHoriz: Ellipsis,
  notificationsOff: BellOff,
  notifications: Bell,
  pause: Pause,
  payment: CreditCard,
  person: User,
  phone: Phone,
  photo: ImageIcon,
  play: Play,
  print: Printer,
  refresh: RefreshCw,
  rewind: Rewind,
  search: Search,
  send: Send,
  settings: Settings,
  share: Share2,
  shoppingCart: ShoppingCart,
  skipNext: SkipForward,
  skipPrevious: SkipBack,
  star: Star,
  starHalf: StarHalf,
  starOff: StarOff,
  stop: Square,
  upload: Upload,
  visibility: Eye,
  visibilityOff: EyeOff,
  volumeDown: Volume1,
  volumeMute: Volume,
  volumeOff: VolumeX,
  volumeUp: Volume2,
  warning: TriangleAlert,
} as const;

let Glyph = $derived(typeof name === "string" ? iconComponents[name] : undefined);
let customPath = $derived(typeof name === "object" && "svgPath" in name ? name.svgPath : undefined);
let hasLabel = $derived(hasAttributeValue(accessibility?.label));
let decorative = $derived(!hasLabel && !hasAttributeValue(accessibility?.description));
let glyphAttributes = $derived({
  role: hasLabel ? ("img" as const) : undefined,
  "aria-label": accessibility?.label,
  "aria-description": accessibility?.description,
  "aria-hidden": decorative ? true : null,
});
let classes = $derived(["inline-flex size-6 text-inherit", weight !== undefined && weightClasses]);
</script>

<span data-a2ui-icon class={classes} style:--a2ui-weight={weight} {...commonAttributes(accessibility)}>
  {#if Glyph}
    <Glyph class="size-6 text-inherit" {...glyphAttributes} />
  {:else}
    <svg
      class="size-6 fill-current text-inherit"
      viewBox="0 0 24 24"
      role={hasLabel ? "img" : undefined}
      aria-label={accessibility?.label}
      aria-description={accessibility?.description}
      aria-hidden={decorative ? true : undefined}
    >
      <path d={customPath ?? ""}></path>
    </svg>
  {/if}
</span>
