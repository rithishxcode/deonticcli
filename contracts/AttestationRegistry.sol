// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

/// @title AttestationRegistry
/// @notice Optional on-chain anchor for attestation reports. Posting the
/// Merkle roots here upgrades the credibility claim from "trust our
/// signature" to "verify the anchor on-chain yourself": the anchor's block
/// timestamp is an immutable upper bound on when the commitment existed.
///
/// The hashing scheme mirrors the Rust implementation exactly:
/// - leaf  = keccak256(abi.encode(keccak256(bytes(entityId)),
///                                keccak256(bytes(asset)), amount, timestamp))
/// - pair  = keccak256(min(a,b) || max(a,b))   (OpenZeppelin-compatible)
/// - an odd node at any level is promoted unchanged
contract AttestationRegistry {
    struct Anchor {
        bytes32 ledgerRoot;
        bytes32 chainRoot;
        uint256 blockNumber; // the attested Base block height
        uint256 anchoredAt; // block.timestamp when the anchor landed
        address submitter;
    }

    address public owner;
    mapping(address => bool) public authorizedSubmitters;
    Anchor[] private _anchors;

    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);
    event SubmitterAuthorizationChanged(address indexed submitter, bool authorized);
    event Anchored(
        uint256 indexed id,
        bytes32 ledgerRoot,
        bytes32 chainRoot,
        uint256 blockNumber,
        address indexed submitter
    );

    error NotOwner();
    error NotAuthorizedSubmitter();
    error ZeroAddress();

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner();
        _;
    }

    modifier onlyAuthorizedSubmitter() {
        if (!authorizedSubmitters[msg.sender]) revert NotAuthorizedSubmitter();
        _;
    }

    constructor() {
        owner = msg.sender;
        authorizedSubmitters[msg.sender] = true;
        emit OwnershipTransferred(address(0), msg.sender);
        emit SubmitterAuthorizationChanged(msg.sender, true);
    }

    function transferOwnership(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        emit OwnershipTransferred(owner, newOwner);
        owner = newOwner;
    }

    function setAuthorizedSubmitter(
        address submitter,
        bool authorized
    ) external onlyOwner {
        if (submitter == address(0)) revert ZeroAddress();
        authorizedSubmitters[submitter] = authorized;
        emit SubmitterAuthorizationChanged(submitter, authorized);
    }

    function anchor(
        bytes32 ledgerRoot,
        bytes32 chainRoot,
        uint256 blockNumber
    ) external onlyAuthorizedSubmitter returns (uint256 id) {
        id = _anchors.length;
        _anchors.push(
            Anchor({
                ledgerRoot: ledgerRoot,
                chainRoot: chainRoot,
                blockNumber: blockNumber,
                anchoredAt: block.timestamp,
                submitter: msg.sender
            })
        );
        emit Anchored(id, ledgerRoot, chainRoot, blockNumber, msg.sender);
    }

    function anchors(uint256 id) external view returns (Anchor memory) {
        return _anchors[id];
    }

    function count() external view returns (uint256) {
        return _anchors.length;
    }

    /// @notice Leaf hash for one normalized entry; must equal
    /// `Entry::leaf_hash` in the Rust core and `leafHash` in vectors/verify.ts.
    function leafHash(
        string calldata entityId,
        string calldata asset,
        uint256 amount,
        uint256 timestamp
    ) public pure returns (bytes32) {
        return
            keccak256(
                abi.encode(
                    keccak256(bytes(entityId)),
                    keccak256(bytes(asset)),
                    amount,
                    timestamp
                )
            );
    }

    /// @notice Verify a Merkle inclusion proof against an anchored root.
    /// Sorted-pair hashing means no position bits are needed.
    function verifyInclusion(
        bytes32 root,
        bytes32 leaf,
        bytes32[] calldata proof
    ) public pure returns (bool) {
        bytes32 acc = leaf;
        for (uint256 i = 0; i < proof.length; i++) {
            bytes32 sibling = proof[i];
            acc = acc <= sibling
                ? keccak256(abi.encodePacked(acc, sibling))
                : keccak256(abi.encodePacked(sibling, acc));
        }
        return acc == root;
    }
}
