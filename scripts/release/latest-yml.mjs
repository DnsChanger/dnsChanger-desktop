/**
 * The file an installed app (2.3.x or newer) reads from a GitHub release.
 * Usage: node latest-yml.mjs <installer>[,<installer>...] <version> [staging percentage]
 * The first installer is the one named at the top level.
 */
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { basename, dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'

/** The oldest kernel the Linux packages run on; an older system is not offered them. */
const LINUX_FLOOR = '5.15.0'

export function latestYml({ files, version, date, staging, minimumSystemVersion }) {
	if (files.some((file) => /\s/.test(file.name)))
		throw new Error('GitHub turns spaces in asset names into dots')

	if (staging !== undefined && !(staging >= 1 && staging <= 100))
		throw new Error('The staging percentage is between 1 and 100')

	const entries = files.map(({ name, bytes }) => ({
		name,
		size: bytes.length,
		sha512: createHash('sha512').update(bytes).digest('base64'),
	}))

	return [
		`version: ${version}`,
		'files:',
		...entries.flatMap(({ name, sha512, size }) => [
			`  - url: ${name}`,
			`    sha512: ${sha512}`,
			`    size: ${size}`,
		]),
		`path: ${entries[0].name}`,
		`sha512: ${entries[0].sha512}`,
		...(staging === undefined ? [] : [`stagingPercentage: ${staging}`]),
		...(minimumSystemVersion === undefined
			? []
			: [`minimumSystemVersion: ${minimumSystemVersion}`]),
		`releaseDate: '${date.toISOString()}'`,
		'',
	].join('\n')
}

function releaseFile(installer) {
	if (installer.endsWith('.exe')) return 'latest.yml'

	return /arm64|aarch64/.test(installer) ? 'latest-linux-arm64.yml' : 'latest-linux.yml'
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
	const [list, version, staging] = process.argv.slice(2)
	const paths = list.split(',')
	const name = releaseFile(basename(paths[0]))

	const yml = latestYml({
		files: paths.map((path) => ({ name: basename(path), bytes: readFileSync(path) })),
		version,
		date: new Date(),
		staging: staging === undefined ? undefined : Number(staging),
		minimumSystemVersion: name === 'latest.yml' ? undefined : LINUX_FLOOR,
	})

	writeFileSync(join(dirname(paths[0]), name), yml)
}
