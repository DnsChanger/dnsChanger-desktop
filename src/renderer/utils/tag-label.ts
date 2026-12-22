import type { TranslationFunctions } from '../../i18n/i18n-types'

/** Common tags of the public list; any other one is shown as it comes. */
export function tagLabel(LL: TranslationFunctions, tag: string): string {
	const labels: Record<string, () => string> = {
		web: LL.explore.tagWeb,
		gaming: LL.explore.tagGaming,
		iran: LL.explore.tagIran,
		ai: LL.explore.tagAi,
		'ad blocker': LL.explore.tagAdBlocker,
		ads: LL.explore.tagAds,
	}

	return labels[tag.toLowerCase()]?.() ?? tag
}
