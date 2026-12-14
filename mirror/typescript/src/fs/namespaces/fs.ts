// The `Fs` namespace: the functions of `std::fs`, of its types and of `Path` that ask the file
// system, by the names the IR gives them.
export {
	chown, copy, createDir, createDirAll, absolute, canonicalize, dirBuilderCreate, dirBuilderMode, dirBuilderNew, dirBuilderRecursive,
	exists, hardLink, lchown, metadata, pathCanonicalize, pathExists, pathIsDir, pathIsFile, pathIsSymlink, pathMetadata,
	pathReadDir, pathReadLink, pathSymlinkMetadata, pathTryExists, read, readDir, readLink, readToString, removeDir,
	removeFile, rename, renameNoreplace, setPermissions, setPermissionsNofollow, softLink, symlink,
	symlinkMetadata, write,
} from "../functions.ts";
export {
	dropFile, fileCreate, fileCreateNew, fileMetadata, fileOpen, fileOptions, fileSetLen,
	fileSetPermissions, fileSyncAll, fileSyncData, fileTryClone,
	openOptionsAppend, openOptionsCreate, openOptionsCreateNew, openOptionsCustomFlags, openOptionsMode, openOptionsNew,
	openOptionsOpen, openOptionsRead, openOptionsTruncate, openOptionsWrite,
} from "../file.ts";
export { fileLock, fileLockShared, fileTryLock, fileTryLockShared, fileUnlock } from "../file-locks.ts";
export {
	fileCreateBuffered, fileOpenBuffered, fileSetModified, fileSetTimes, fileTimesNew, fileTimesSetAccessed,
	fileTimesSetModified, setTimes, setTimesNofollow,
} from "../file-io.ts";
export {
	accessed as metadataAccessed, created as metadataCreated, fileType as metadataFileType, fromMode as permissionsFromMode,
	isBlockDevice as fileTypeIsBlockDevice, isCharDevice as fileTypeIsCharDevice, isDir as fileTypeIsDir,
	isFifo as fileTypeIsFifo, isFile as fileTypeIsFile, isSocket as fileTypeIsSocket, isSymlink as fileTypeIsSymlink,
	len as metadataLen, metadataAtime, metadataAtimeNsec, metadataBlksize, metadataBlocks, metadataCtime,
	metadataCtimeNsec, metadataDev, metadataGid, metadataIno, metadataIsDir, metadataIsFile, metadataIsSymlink,
	metadataMode, metadataMtime, metadataMtimeNsec, metadataNlink, metadataRdev, metadataSize, metadataUid,
	modified as metadataModified, permissions as metadataPermissions, permissionsMode, readonly as permissionsReadonly,
	setMode as permissionsSetMode, setReadonly as permissionsSetReadonly,
} from "../metadata.ts";
export { dirEntryFileName, dirEntryFileType, dirEntryIno, dirEntryMetadata, dirEntryPath } from "../read-dir.ts";
export { removeDirAll } from "../remove.ts";
