use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// DAPP 模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DappTemplate {
    /// 模板 ID
    pub id: String,
    /// 模板名称
    pub name: String,
    /// 模板描述
    pub description: String,
    /// DAPP 类型
    pub dapp_type: String,
    /// 区块链网络
    pub blockchain: String,
    /// 前端框架
    pub frontend_framework: String,
    /// 智能合约模板
    pub smart_contract_templates: Vec<SmartContractTemplate>,
    /// 前端组件模板
    pub frontend_templates: Vec<FrontendTemplate>,
    /// 配置模板
    pub config_templates: HashMap<String, String>,
    /// 部署脚本模板
    pub deployment_templates: Vec<String>,
}

/// 智能合约模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartContractTemplate {
    /// 合约名称
    pub name: String,
    /// 合约文件路径
    pub path: String,
    /// 合约内容
    pub content: String,
    /// 部署参数
    pub deployment_params: Vec<String>,
}

/// 前端组件模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontendTemplate {
    /// 组件名称
    pub name: String,
    /// 组件文件路径
    pub path: String,
    /// 组件内容
    pub content: String,
    /// 组件类型
    pub component_type: String,
}

/// DAPP 模板库
pub struct DappTemplateLibrary {
    /// 模板映射
    templates: HashMap<String, DappTemplate>,
}

impl DappTemplateLibrary {
    /// 创建新的 DAPP 模板库
    pub fn new() -> Self {
        let mut library = Self {
            templates: HashMap::new(),
        };

        // 初始化内置模板
        library.initialize_templates();
        library
    }

    /// 初始化内置模板
    fn initialize_templates(&mut self) {
        // DeFi 模板
        self.templates.insert(
            "defi-lending".to_string(),
            self.create_defi_lending_template(),
        );

        // NFT 模板
        self.templates.insert(
            "nft-marketplace".to_string(),
            self.create_nft_marketplace_template(),
        );

        // DAO 模板
        self.templates.insert(
            "dao-governance".to_string(),
            self.create_dao_governance_template(),
        );

        // 游戏模板
        self.templates
            .insert("game-items".to_string(), self.create_game_items_template());

        // 社交模板
        self.templates.insert(
            "social-profile".to_string(),
            self.create_social_profile_template(),
        );

        // 供应链模板
        self.templates.insert(
            "supply-chain".to_string(),
            self.create_supply_chain_template(),
        );

        // 医疗健康模板
        self.templates
            .insert("healthcare".to_string(), self.create_healthcare_template());

        // 教育模板
        self.templates
            .insert("education".to_string(), self.create_education_template());

        // 房地产模板
        self.templates.insert(
            "real-estate".to_string(),
            self.create_real_estate_template(),
        );

        // 能源管理模板
        self.templates
            .insert("energy".to_string(), self.create_energy_template());
    }

    /// 获取模板
    pub fn get_template(&self, template_id: &str) -> Option<&DappTemplate> {
        self.templates.get(template_id)
    }

    /// 获取所有模板
    pub fn get_all_templates(&self) -> Vec<&DappTemplate> {
        self.templates.values().collect()
    }

    /// 按类型获取模板
    pub fn get_templates_by_type(&self, dapp_type: &str) -> Vec<&DappTemplate> {
        self.templates
            .values()
            .filter(|template| template.dapp_type == dapp_type)
            .collect()
    }

    /// 创建 DeFi 借贷模板
    fn create_defi_lending_template(&self) -> DappTemplate {
        let lending_contract = SmartContractTemplate {
            name: "LendingProtocol".to_string(),
            path: "contracts/LendingProtocol.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract LendingProtocol {
    mapping(address => uint256) public deposits;
    mapping(address => uint256) public borrows;
    uint256 public totalDeposits;
    uint256 public totalBorrows;
    uint256 public interestRate;

    event Deposited(address indexed user, uint256 amount);
    event Borrowed(address indexed user, uint256 amount);
    event Repaid(address indexed user, uint256 amount);
    event Withdrawn(address indexed user, uint256 amount);

    constructor(uint256 _interestRate) {
        interestRate = _interestRate;
    }

    function deposit() external payable {
        deposits[msg.sender] += msg.value;
        totalDeposits += msg.value;
        emit Deposited(msg.sender, msg.value);
    }

    function borrow(uint256 amount) external {
        require(amount <= totalDeposits * 80 / 100, "Insufficient liquidity");
        borrows[msg.sender] += amount;
        totalBorrows += amount;
        payable(msg.sender).transfer(amount);
        emit Borrowed(msg.sender, amount);
    }

    function repay() external payable {
        uint256 amount = msg.value;
        require(amount <= borrows[msg.sender], "Amount exceeds borrow balance");
        borrows[msg.sender] -= amount;
        totalBorrows -= amount;
        emit Repaid(msg.sender, amount);
    }

    function withdraw(uint256 amount) external {
        require(amount <= deposits[msg.sender], "Amount exceeds deposit balance");
        require(totalDeposits - amount >= totalBorrows, "Insufficient liquidity");
        deposits[msg.sender] -= amount;
        totalDeposits -= amount;
        payable(msg.sender).transfer(amount);
        emit Withdrawn(msg.sender, amount);
    }
}
"#
            .to_string(),
            deployment_params: vec!["100".to_string()],
        };

        let frontend_template = FrontendTemplate {
            name: "LendingDashboard".to_string(),
            path: "src/components/LendingDashboard.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './LendingDashboard.css';

const LendingDashboard = ({ web3, contract }) => {
  const [depositAmount, setDepositAmount] = useState('');
  const [borrowAmount, setBorrowAmount] = useState('');
  const [userDeposit, setUserDeposit] = useState('0');
  const [userBorrow, setUserBorrow] = useState('0');
  const [totalDeposits, setTotalDeposits] = useState('0');
  const [totalBorrows, setTotalBorrows] = useState('0');
  const [interestRate, setInterestRate] = useState('0');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      // Get user data
      const deposit = await contract.methods.deposits(userAddress).call();
      const borrow = await contract.methods.borrows(userAddress).call();
      
      // Get global data
      const totalDep = await contract.methods.totalDeposits().call();
      const totalBor = await contract.methods.totalBorrows().call();
      const rate = await contract.methods.interestRate().call();

      setUserDeposit(web3.utils.fromWei(deposit, 'ether'));
      setUserBorrow(web3.utils.fromWei(borrow, 'ether'));
      setTotalDeposits(web3.utils.fromWei(totalDep, 'ether'));
      setTotalBorrows(web3.utils.fromWei(totalBor, 'ether'));
      setInterestRate(rate);
    } catch (error) {
      console.error('Error loading data:', error);
    }
  };

  const handleDeposit = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !depositAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();
      const amount = web3.utils.toWei(depositAmount, 'ether');

      await contract.methods.deposit().send({
        from: accounts[0],
        value: amount
      });

      alert('Deposit successful!');
      setDepositAmount('');
      loadData();
    } catch (error) {
      console.error('Error depositing:', error);
      alert('Deposit failed!');
    } finally {
      setLoading(false);
    }
  };

  const handleBorrow = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !borrowAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();
      const amount = web3.utils.toWei(borrowAmount, 'ether');

      await contract.methods.borrow(amount).send({
        from: accounts[0]
      });

      alert('Borrow successful!');
      setBorrowAmount('');
      loadData();
    } catch (error) {
      console.error('Error borrowing:', error);
      alert('Borrow failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="lending-dashboard">
      <h2>Lending Protocol</h2>
      
      <div className="stats">
        <div className="stat-item">
          <h3>Your Deposit</h3>
          <p>{userDeposit} ETH</p>
        </div>
        <div className="stat-item">
          <h3>Your Borrow</h3>
          <p>{userBorrow} ETH</p>
        </div>
        <div className="stat-item">
          <h3>Total Deposits</h3>
          <p>{totalDeposits} ETH</p>
        </div>
        <div className="stat-item">
          <h3>Total Borrows</h3>
          <p>{totalBorrows} ETH</p>
        </div>
        <div className="stat-item">
          <h3>Interest Rate</h3>
          <p>{interestRate}%</p>
        </div>
      </div>

      <div className="actions">
        <form onSubmit={handleDeposit} className="action-form">
          <h3>Deposit ETH</h3>
          <input
            type="number"
            step="0.01"
            placeholder="Amount (ETH)"
            value={depositAmount}
            onChange={(e) => setDepositAmount(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Depositing...' : 'Deposit'}
          </button>
        </form>

        <form onSubmit={handleBorrow} className="action-form">
          <h3>Borrow ETH</h3>
          <input
            type="number"
            step="0.01"
            placeholder="Amount (ETH)"
            value={borrowAmount}
            onChange={(e) => setBorrowAmount(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Borrowing...' : 'Borrow'}
          </button>
        </form>
      </div>
    </div>
  );
};

export default LendingDashboard;
"#
            .to_string(),
            component_type: "dashboard".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying LendingProtocol with the account:', deployer.address);

  const LendingProtocol = await ethers.getContractFactory('LendingProtocol');
  const lendingProtocol = await LendingProtocol.deploy(100); // 100% interest rate

  await lendingProtocol.deployed();

  console.log('LendingProtocol deployed to:', lendingProtocol.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "defi-lending".to_string(),
            name: "DeFi Lending Protocol".to_string(),
            description:
                "A decentralized lending protocol allowing users to deposit and borrow ETH"
                    .to_string(),
            dapp_type: "DeFi".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![lending_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建 NFT 市场模板
    fn create_nft_marketplace_template(&self) -> DappTemplate {
        let nft_contract = SmartContractTemplate {
            name: "NFTMarketplace".to_string(),
            path: "contracts/NFTMarketplace.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/Counters.sol";

contract NFTMarketplace is ERC721, Ownable {
    using Counters for Counters.Counter;
    Counters.Counter private _tokenIds;

    struct NFT {
        uint256 tokenId;
        address creator;
        string uri;
        uint256 price;
        bool forSale;
    }

    mapping(uint256 => NFT) public nfts;
    mapping(uint256 => address) public tokenOwners;

    event NFTCreated(uint256 tokenId, address creator, string uri, uint256 price);
    event NFTListed(uint256 tokenId, uint256 price);
    event NFTSold(uint256 tokenId, address buyer, uint256 price);

    constructor() ERC721("MarketplaceNFT", "MNFT") {}

    function createNFT(string memory uri, uint256 price) public returns (uint256) {
        _tokenIds.increment();
        uint256 newTokenId = _tokenIds.current();
        
        _safeMint(msg.sender, newTokenId);
        
        nfts[newTokenId] = NFT({
            tokenId: newTokenId,
            creator: msg.sender,
            uri: uri,
            price: price,
            forSale: true
        });
        
        tokenOwners[newTokenId] = msg.sender;
        
        emit NFTCreated(newTokenId, msg.sender, uri, price);
        return newTokenId;
    }

    function buyNFT(uint256 tokenId) public payable {
        NFT memory nft = nfts[tokenId];
        require(nft.forSale, "NFT not for sale");
        require(msg.value >= nft.price, "Insufficient funds");
        require(tokenOwners[tokenId] != msg.sender, "Cannot buy your own NFT");

        address seller = tokenOwners[tokenId];
        tokenOwners[tokenId] = msg.sender;
        nfts[tokenId].forSale = false;

        _transfer(seller, msg.sender, tokenId);
        payable(seller).transfer(msg.value);

        emit NFTSold(tokenId, msg.sender, msg.value);
    }

    function listNFT(uint256 tokenId, uint256 price) public {
        require(tokenOwners[tokenId] == msg.sender, "Not the owner");
        nfts[tokenId].price = price;
        nfts[tokenId].forSale = true;
        emit NFTListed(tokenId, price);
    }

    function getNFT(uint256 tokenId) public view returns (NFT memory) {
        return nfts[tokenId];
    }

    function getAllNFTs() public view returns (NFT[] memory) {
        uint256 totalNFTs = _tokenIds.current();
        NFT[] memory result = new NFT[](totalNFTs);
        
        for (uint256 i = 1; i <= totalNFTs; i++) {
            result[i-1] = nfts[i];
        }
        
        return result;
    }
}
"#
            .to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "NFTMarketplace".to_string(),
            path: "src/components/NFTMarketplace.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './NFTMarketplace.css';

const NFTMarketplace = ({ web3, contract }) => {
  const [nfts, setNfts] = useState([]);
  const [uri, setUri] = useState('');
  const [price, setPrice] = useState('');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadNFTs();
  }, []);

  const loadNFTs = async () => {
    if (!web3 || !contract) return;

    try {
      const allNFTs = await contract.methods.getAllNFTs().call();
      setNfts(allNFTs);
    } catch (error) {
      console.error('Error loading NFTs:', error);
    }
  };

  const createNFT = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !uri || !price) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();
      const ethPrice = web3.utils.toWei(price, 'ether');

      await contract.methods.createNFT(uri, ethPrice).send({
        from: accounts[0]
      });

      alert('NFT created successfully!');
      setUri('');
      setPrice('');
      loadNFTs();
    } catch (error) {
      console.error('Error creating NFT:', error);
      alert('NFT creation failed!');
    } finally {
      setLoading(false);
    }
  };

  const buyNFT = async (tokenId, price) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.buyNFT(tokenId).send({
        from: accounts[0],
        value: price
      });

      alert('NFT purchased successfully!');
      loadNFTs();
    } catch (error) {
      console.error('Error buying NFT:', error);
      alert('NFT purchase failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="nft-marketplace">
      <h2>NFT Marketplace</h2>

      <div className="create-nft">
        <h3>Create NFT</h3>
        <form onSubmit={createNFT}>
          <input
            type="text"
            placeholder="NFT Metadata URI"
            value={uri}
            onChange={(e) => setUri(e.target.value)}
            required
          />
          <input
            type="number"
            step="0.01"
            placeholder="Price (ETH)"
            value={price}
            onChange={(e) => setPrice(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Creating...' : 'Create NFT'}
          </button>
        </form>
      </div>

      <div className="nft-grid">
        {nfts.map((nft) => (
          <div key={nft.tokenId} className="nft-card">
            <div className="nft-image">
              <img src={nft.uri} alt={`NFT ${nft.tokenId}`} />
            </div>
            <div className="nft-info">
              <h4>NFT #{nft.tokenId}</h4>
              <p>Creator: {nft.creator}</p>
              <p>Price: {web3 ? web3.utils.fromWei(nft.price, 'ether') : 0} ETH</p>
              {nft.forSale ? (
                <button 
                  onClick={() => buyNFT(nft.tokenId, nft.price)}
                  disabled={loading}
                >
                  {loading ? 'Buying...' : 'Buy NFT'}
                </button>
              ) : (
                <button disabled>Sold</button>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};

export default NFTMarketplace;
"#
            .to_string(),
            component_type: "marketplace".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  },
  dependencies: {
    '@openzeppelin/contracts': '^4.8.0'
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying NFTMarketplace with the account:', deployer.address);

  const NFTMarketplace = await ethers.getContractFactory('NFTMarketplace');
  const nftMarketplace = await NFTMarketplace.deploy();

  await nftMarketplace.deployed();

  console.log('NFTMarketplace deployed to:', nftMarketplace.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "nft-marketplace".to_string(),
            name: "NFT Marketplace".to_string(),
            description: "A decentralized marketplace for creating and trading NFTs".to_string(),
            dapp_type: "NFT".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![nft_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建 DAO 治理模板
    fn create_dao_governance_template(&self) -> DappTemplate {
        let dao_contract = SmartContractTemplate {
            name: "DAOGovernance".to_string(),
            path: "contracts/DAOGovernance.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

contract DAOGovernance is ERC20, Ownable {
    struct Proposal {
        uint256 id;
        string description;
        uint256 voteCount;
        bool executed;
        uint256 endTime;
    }

    mapping(uint256 => Proposal) public proposals;
    mapping(uint256 => mapping(address => bool)) public votes;
    uint256 public proposalCount;
    uint256 public votingPeriod;

    event ProposalCreated(uint256 id, string description, uint256 endTime);
    event Voted(uint256 proposalId, address voter, uint256 votes);
    event ProposalExecuted(uint256 id, bool executed);

    constructor(uint256 _initialSupply, uint256 _votingPeriod) ERC20("DAO Token", "DAOT") {
        _mint(msg.sender, _initialSupply);
        votingPeriod = _votingPeriod;
    }

    function createProposal(string memory description) public {
        require(balanceOf(msg.sender) > 0, "Must hold DAO tokens to create proposals");
        
        uint256 id = proposalCount;
        proposalCount++;
        
        proposals[id] = Proposal({
            id: id,
            description: description,
            voteCount: 0,
            executed: false,
            endTime: block.timestamp + votingPeriod
        });
        
        emit ProposalCreated(id, description, proposals[id].endTime);
    }

    function vote(uint256 proposalId) public {
        require(balanceOf(msg.sender) > 0, "Must hold DAO tokens to vote");
        require(!votes[proposalId][msg.sender], "Already voted on this proposal");
        require(block.timestamp < proposals[proposalId].endTime, "Voting period ended");
        require(!proposals[proposalId].executed, "Proposal already executed");
        
        uint256 voterBalance = balanceOf(msg.sender);
        proposals[proposalId].voteCount += voterBalance;
        votes[proposalId][msg.sender] = true;
        
        emit Voted(proposalId, msg.sender, voterBalance);
    }

    function executeProposal(uint256 proposalId) public {
        require(block.timestamp >= proposals[proposalId].endTime, "Voting period not ended");
        require(!proposals[proposalId].executed, "Proposal already executed");
        
        proposals[proposalId].executed = true;
        emit ProposalExecuted(proposalId, true);
    }

    function getProposal(uint256 proposalId) public view returns (Proposal memory) {
        return proposals[proposalId];
    }

    function getAllProposals() public view returns (Proposal[] memory) {
        Proposal[] memory result = new Proposal[](proposalCount);
        
        for (uint256 i = 0; i < proposalCount; i++) {
            result[i] = proposals[i];
        }
        
        return result;
    }
}
"#
            .to_string(),
            deployment_params: vec!["1000000000000000000000".to_string(), "86400".to_string()],
        };

        let frontend_template = FrontendTemplate {
            name: "DAOGovernance".to_string(),
            path: "src/components/DAOGovernance.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './DAOGovernance.css';

const DAOGovernance = ({ web3, contract }) => {
  const [proposals, setProposals] = useState([]);
  const [proposalDescription, setProposalDescription] = useState('');
  const [loading, setLoading] = useState(false);
  const [tokenBalance, setTokenBalance] = useState('0');

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      // Get token balance
      const balance = await contract.methods.balanceOf(userAddress).call();
      setTokenBalance(web3.utils.fromWei(balance, 'ether'));

      // Get proposals
      const proposalCount = await contract.methods.proposalCount().call();
      const loadedProposals = [];

      for (let i = 0; i < proposalCount; i++) {
        const proposal = await contract.methods.getProposal(i).call();
        const hasVoted = await contract.methods.votes(i, userAddress).call();
        loadedProposals.push({ ...proposal, hasVoted });
      }

      setProposals(loadedProposals);
    } catch (error) {
      console.error('Error loading data:', error);
    }
  };

  const createProposal = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !proposalDescription) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.createProposal(proposalDescription).send({
        from: accounts[0]
      });

      alert('Proposal created successfully!');
      setProposalDescription('');
      loadData();
    } catch (error) {
      console.error('Error creating proposal:', error);
      alert('Proposal creation failed!');
    } finally {
      setLoading(false);
    }
  };

  const voteOnProposal = async (proposalId) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.vote(proposalId).send({
        from: accounts[0]
      });

      alert('Vote submitted successfully!');
      loadData();
    } catch (error) {
      console.error('Error voting:', error);
      alert('Voting failed!');
    } finally {
      setLoading(false);
    }
  };

  const executeProposal = async (proposalId) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.executeProposal(proposalId).send({
        from: accounts[0]
      });

      alert('Proposal executed successfully!');
      loadData();
    } catch (error) {
      console.error('Error executing proposal:', error);
      alert('Proposal execution failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="dao-governance">
      <h2>DAO Governance</h2>
      
      <div className="user-info">
        <h3>Your DAO Token Balance</h3>
        <p>{tokenBalance} DAOT</p>
      </div>

      <div className="create-proposal">
        <h3>Create Proposal</h3>
        <form onSubmit={createProposal}>
          <textarea
            placeholder="Proposal description"
            value={proposalDescription}
            onChange={(e) => setProposalDescription(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Creating...' : 'Create Proposal'}
          </button>
        </form>
      </div>

      <div className="proposals">
        <h3>Active Proposals</h3>
        {proposals.length === 0 ? (
          <p>No proposals yet. Create the first one!</p>
        ) : (
          proposals.map((proposal) => (
            <div key={proposal.id} className="proposal-card">
              <h4>Proposal #{proposal.id}</h4>
              <p className="description">{proposal.description}</p>
              <p className="vote-count">Votes: {web3 ? web3.utils.fromWei(proposal.voteCount, 'ether') : 0} DAOT</p>
              <p className="end-time">
                Voting ends: {new Date(proposal.endTime * 1000).toLocaleString()}
              </p>
              
              <div className="proposal-actions">
                {!proposal.hasVoted && !proposal.executed ? (
                  <button 
                    onClick={() => voteOnProposal(proposal.id)}
                    disabled={loading}
                  >
                    {loading ? 'Voting...' : 'Vote'}
                  </button>
                ) : proposal.hasVoted ? (
                  <button disabled>Voted</button>
                ) : null}
                
                {!proposal.executed && Date.now() > proposal.endTime * 1000 ? (
                  <button 
                    onClick={() => executeProposal(proposal.id)}
                    disabled={loading}
                  >
                    {loading ? 'Executing...' : 'Execute'}
                  </button>
                ) : proposal.executed ? (
                  <button disabled>Executed</button>
                ) : null}
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default DAOGovernance;
"#.to_string(),
            component_type: "governance".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  },
  dependencies: {
    '@openzeppelin/contracts': '^4.8.0'
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying DAOGovernance with the account:', deployer.address);

  const DAOGovernance = await ethers.getContractFactory('DAOGovernance');
  // Deploy with 1000 tokens (18 decimals) and 24 hour voting period
  const daoGovernance = await DAOGovernance.deploy(
    ethers.utils.parseEther('1000'),
    86400
  );

  await daoGovernance.deployed();

  console.log('DAOGovernance deployed to:', daoGovernance.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "dao-governance".to_string(),
            name: "DAO Governance".to_string(),
            description: "A decentralized autonomous organization with token-based governance"
                .to_string(),
            dapp_type: "DAO".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![dao_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建游戏物品模板
    fn create_game_items_template(&self) -> DappTemplate {
        let game_contract = SmartContractTemplate {
            name: "GameItems".to_string(),
            path: "contracts/GameItems.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

import "@openzeppelin/contracts/token/ERC1155/ERC1155.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

contract GameItems is ERC1155, Ownable {
    uint256 public constant SWORD = 0;
    uint256 public constant SHIELD = 1;
    uint256 public constant POTION = 2;
    uint256 public constant GOLD = 3;

    mapping(uint256 => string) public itemNames;
    mapping(uint256 => uint256) public itemSupply;

    event ItemMinted(address indexed to, uint256 indexed id, uint256 amount);
    event ItemTransferred(address indexed from, address indexed to, uint256 indexed id, uint256 amount);

    constructor() ERC1155("https://game.example/api/items/{id}.json") {
        itemNames[SWORD] = "Sword";
        itemNames[SHIELD] = "Shield";
        itemNames[POTION] = "Potion";
        itemNames[GOLD] = "Gold";

        // Mint initial items to contract owner
        _mint(msg.sender, SWORD, 1, "");
        _mint(msg.sender, SHIELD, 1, "");
        _mint(msg.sender, POTION, 10, "");
        _mint(msg.sender, GOLD, 100, "");

        itemSupply[SWORD] = 1;
        itemSupply[SHIELD] = 1;
        itemSupply[POTION] = 10;
        itemSupply[GOLD] = 100;
    }

    function mintItem(address to, uint256 id, uint256 amount) public onlyOwner {
        _mint(to, id, amount, "");
        itemSupply[id] += amount;
        emit ItemMinted(to, id, amount);
    }

    function transferItem(address to, uint256 id, uint256 amount) public {
        require(balanceOf(msg.sender, id) >= amount, "Insufficient balance");
        safeTransferFrom(msg.sender, to, id, amount, "");
        emit ItemTransferred(msg.sender, to, id, amount);
    }

    function getItemName(uint256 id) public view returns (string memory) {
        return itemNames[id];
    }

    function getItemSupply(uint256 id) public view returns (uint256) {
        return itemSupply[id];
    }

    function getInventory(address owner) public view returns (uint256[] memory, uint256[] memory) {
        uint256[] memory ids = new uint256[](4);
        uint256[] memory balances = new uint256[](4);

        ids[0] = SWORD;
        ids[1] = SHIELD;
        ids[2] = POTION;
        ids[3] = GOLD;

        balances[0] = balanceOf(owner, SWORD);
        balances[1] = balanceOf(owner, SHIELD);
        balances[2] = balanceOf(owner, POTION);
        balances[3] = balanceOf(owner, GOLD);

        return (ids, balances);
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "GameInventory".to_string(),
            path: "src/components/GameInventory.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './GameInventory.css';

const GameInventory = ({ web3, contract }) => {
  const [inventory, setInventory] = useState([]);
  const [transferAddress, setTransferAddress] = useState('');
  const [transferItemId, setTransferItemId] = useState('0');
  const [transferAmount, setTransferAmount] = useState('1');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadInventory();
  }, []);

  const loadInventory = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      // Get inventory
      const [ids, balances] = await contract.methods.getInventory(userAddress).call();

      // Get item names
      const items = [];
      for (let i = 0; i < ids.length; i++) {
        const name = await contract.methods.getItemName(ids[i]).call();
        items.push({
          id: ids[i],
          name,
          balance: balances[i]
        });
      }

      setInventory(items);
    } catch (error) {
      console.error('Error loading inventory:', error);
    }
  };

  const transferItem = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !transferAddress || !transferItemId || !transferAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.transferItem(transferAddress, transferItemId, transferAmount).send({
        from: accounts[0]
      });

      alert('Item transferred successfully!');
      setTransferAddress('');
      setTransferItemId('0');
      setTransferAmount('1');
      loadInventory();
    } catch (error) {
      console.error('Error transferring item:', error);
      alert('Item transfer failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="game-inventory">
      <h2>Game Inventory</h2>

      <div className="inventory">
        <h3>Your Items</h3>
        <div className="items-grid">
          {inventory.map((item) => (
            <div key={item.id} className="item-card">
              <div className="item-icon">
                {/* Item icon would go here */}
                <div className="icon-placeholder">{item.name.charAt(0)}</div>
              </div>
              <div className="item-info">
                <h4>{item.name}</h4>
                <p>Quantity: {item.balance}</p>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="transfer-form">
        <h3>Transfer Item</h3>
        <form onSubmit={transferItem}>
          <div className="form-group">
            <label>Recipient Address</label>
            <input
              type="text"
              placeholder="0x..."
              value={transferAddress}
              onChange={(e) => setTransferAddress(e.target.value)}
              required
            />
          </div>
          <div className="form-group">
            <label>Item</label>
            <select
              value={transferItemId}
              onChange={(e) => setTransferItemId(e.target.value)}
              required
            >
              <option value="0">Sword</option>
              <option value="1">Shield</option>
              <option value="2">Potion</option>
              <option value="3">Gold</option>
            </select>
          </div>
          <div className="form-group">
            <label>Amount</label>
            <input
              type="number"
              min="1"
              value={transferAmount}
              onChange={(e) => setTransferAmount(e.target.value)}
              required
            />
          </div>
          <button type="submit" disabled={loading}>
            {loading ? 'Transferring...' : 'Transfer'}
          </button>
        </form>
      </div>
    </div>
  );
};

export default GameInventory;
"#
            .to_string(),
            component_type: "inventory".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  },
  dependencies: {
    '@openzeppelin/contracts': '^4.8.0'
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying GameItems with the account:', deployer.address);

  const GameItems = await ethers.getContractFactory('GameItems');
  const gameItems = await GameItems.deploy();

  await gameItems.deployed();

  console.log('GameItems deployed to:', gameItems.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "game-items".to_string(),
            name: "Game Items".to_string(),
            description: "A game item system using ERC-1155 tokens".to_string(),
            dapp_type: "Game".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![game_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建社交档案模板
    fn create_social_profile_template(&self) -> DappTemplate {
        let social_contract = SmartContractTemplate {
            name: "SocialProfile".to_string(),
            path: "contracts/SocialProfile.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract SocialProfile {
    struct Profile {
        string username;
        string bio;
        string avatar;
        uint256 followers;
        uint256 following;
        bool exists;
    }

    mapping(address => Profile) public profiles;
    mapping(address => mapping(address => bool)) public follows;

    event ProfileCreated(address indexed user, string username);
    event ProfileUpdated(address indexed user, string username, string bio, string avatar);
    event Followed(address indexed follower, address indexed following);
    event Unfollowed(address indexed follower, address indexed following);

    function createProfile(string memory username, string memory bio, string memory avatar) public {
        require(!profiles[msg.sender].exists, "Profile already exists");
        
        profiles[msg.sender] = Profile({
            username: username,
            bio: bio,
            avatar: avatar,
            followers: 0,
            following: 0,
            exists: true
        });
        
        emit ProfileCreated(msg.sender, username);
    }

    function updateProfile(string memory username, string memory bio, string memory avatar) public {
        require(profiles[msg.sender].exists, "Profile does not exist");
        
        Profile storage profile = profiles[msg.sender];
        profile.username = username;
        profile.bio = bio;
        profile.avatar = avatar;
        
        emit ProfileUpdated(msg.sender, username, bio, avatar);
    }

    function follow(address user) public {
        require(profiles[msg.sender].exists, "Your profile does not exist");
        require(profiles[user].exists, "User profile does not exist");
        require(!follows[msg.sender][user], "Already following");
        require(msg.sender != user, "Cannot follow yourself");
        
        follows[msg.sender][user] = true;
        profiles[msg.sender].following++;
        profiles[user].followers++;
        
        emit Followed(msg.sender, user);
    }

    function unfollow(address user) public {
        require(profiles[msg.sender].exists, "Your profile does not exist");
        require(profiles[user].exists, "User profile does not exist");
        require(follows[msg.sender][user], "Not following");
        
        follows[msg.sender][user] = false;
        profiles[msg.sender].following--;
        profiles[user].followers--;
        
        emit Unfollowed(msg.sender, user);
    }

    function getProfile(address user) public view returns (Profile memory) {
        return profiles[user];
    }

    function isFollowing(address follower, address following) public view returns (bool) {
        return follows[follower][following];
    }
}
"#
            .to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "SocialProfile".to_string(),
            path: "src/components/SocialProfile.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './SocialProfile.css';

const SocialProfile = ({ web3, contract }) => {
  const [profile, setProfile] = useState(null);
  const [username, setUsername] = useState('');
  const [bio, setBio] = useState('');
  const [avatar, setAvatar] = useState('');
  const [followAddress, setFollowAddress] = useState('');
  const [loading, setLoading] = useState(false);
  const [creatingProfile, setCreatingProfile] = useState(false);

  useEffect(() => {
    loadProfile();
  }, []);

  const loadProfile = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      const userProfile = await contract.methods.getProfile(userAddress).call();
      if (userProfile.exists) {
        setProfile(userProfile);
        setUsername(userProfile.username);
        setBio(userProfile.bio);
        setAvatar(userProfile.avatar);
      }
    } catch (error) {
      console.error('Error loading profile:', error);
    }
  };

  const createOrUpdateProfile = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !username) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      if (profile) {
        // Update existing profile
        await contract.methods.updateProfile(username, bio, avatar).send({
          from: accounts[0]
        });
        alert('Profile updated successfully!');
      } else {
        // Create new profile
        await contract.methods.createProfile(username, bio, avatar).send({
          from: accounts[0]
        });
        alert('Profile created successfully!');
        setCreatingProfile(false);
      }

      loadProfile();
    } catch (error) {
      console.error('Error saving profile:', error);
      alert('Profile operation failed!');
    } finally {
      setLoading(false);
    }
  };

  const handleFollow = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !followAddress) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.follow(followAddress).send({
        from: accounts[0]
      });

      alert('Followed successfully!');
      setFollowAddress('');
    } catch (error) {
      console.error('Error following:', error);
      alert('Follow operation failed!');
    } finally {
      setLoading(false);
    }
  };

  if (!profile && !creatingProfile) {
    return (
      <div className="social-profile">
        <h2>Social Profile</h2>
        <p>You don't have a profile yet. Create one!</p>
        <button onClick={() => setCreatingProfile(true)}>Create Profile</button>
      </div>
    );
  }

  return (
    <div className="social-profile">
      <h2>Social Profile</h2>

      {profile && (
        <div className="profile-card">
          <div className="profile-header">
            <div className="avatar">
              {avatar ? (
                <img src={avatar} alt="Avatar" />
              ) : (
                <div className="avatar-placeholder">{profile.username.charAt(0)}</div>
              )}
            </div>
            <div className="profile-info">
              <h3>{profile.username}</h3>
              <p>{profile.bio}</p>
              <div className="stats">
                <span>Followers: {profile.followers}</span>
                <span>Following: {profile.following}</span>
              </div>
            </div>
          </div>
        </div>
      )}

      <div className="profile-form">
        <h3>{profile ? 'Edit Profile' : 'Create Profile'}</h3>
        <form onSubmit={createOrUpdateProfile}>
          <div className="form-group">
            <label>Username</label>
            <input
              type="text"
              placeholder="Username"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              required
            />
          </div>
          <div className="form-group">
            <label>Bio</label>
            <textarea
              placeholder="About me"
              value={bio}
              onChange={(e) => setBio(e.target.value)}
            />
          </div>
          <div className="form-group">
            <label>Avatar URL</label>
            <input
              type="text"
              placeholder="https://..."
              value={avatar}
              onChange={(e) => setAvatar(e.target.value)}
            />
          </div>
          <button type="submit" disabled={loading}>
            {loading ? 'Saving...' : (profile ? 'Update Profile' : 'Create Profile')}
          </button>
        </form>
      </div>

      <div className="follow-form">
        <h3>Follow User</h3>
        <form onSubmit={handleFollow}>
          <div className="form-group">
            <label>User Address</label>
            <input
              type="text"
              placeholder="0x..."
              value={followAddress}
              onChange={(e) => setFollowAddress(e.target.value)}
              required
            />
          </div>
          <button type="submit" disabled={loading}>
            {loading ? 'Following...' : 'Follow'}
          </button>
        </form>
      </div>
    </div>
  );
};

export default SocialProfile;
"#
            .to_string(),
            component_type: "profile".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying SocialProfile with the account:', deployer.address);

  const SocialProfile = await ethers.getContractFactory('SocialProfile');
  const socialProfile = await SocialProfile.deploy();

  await socialProfile.deployed();

  console.log('SocialProfile deployed to:', socialProfile.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "social-profile".to_string(),
            name: "Social Profile".to_string(),
            description: "A decentralized social profile system with follow functionality"
                .to_string(),
            dapp_type: "Social".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![social_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建供应链模板
    fn create_supply_chain_template(&self) -> DappTemplate {
        let supply_chain_contract = SmartContractTemplate {
            name: "SupplyChain".to_string(),
            path: "contracts/SupplyChain.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract SupplyChain {
    struct Product {
        uint256 id;
        string name;
        string description;
        address manufacturer;
        uint256 manufactureDate;
        string currentLocation;
        bool verified;
    }

    mapping(uint256 => Product) public products;
    mapping(uint256 => mapping(address => bool)) public productHistory;
    uint256 public productCount;

    event ProductCreated(uint256 id, string name, address manufacturer);
    event ProductVerified(uint256 id, address verifier);
    event ProductLocationUpdated(uint256 id, string location);

    function createProduct(string memory name, string memory description, string memory location) public {
        uint256 id = productCount;
        productCount++;

        products[id] = Product({
            id: id,
            name: name,
            description: description,
            manufacturer: msg.sender,
            manufactureDate: block.timestamp,
            currentLocation: location,
            verified: false
        });

        productHistory[id][msg.sender] = true;

        emit ProductCreated(id, name, msg.sender);
    }

    function verifyProduct(uint256 id) public {
        require(productHistory[id][msg.sender], "You are not part of this product's history");
        products[id].verified = true;
        emit ProductVerified(id, msg.sender);
    }

    function updateLocation(uint256 id, string memory location) public {
        require(productHistory[id][msg.sender], "You are not part of this product's history");
        products[id].currentLocation = location;
        emit ProductLocationUpdated(id, location);
    }

    function addToHistory(uint256 id, address participant) public {
        require(productHistory[id][msg.sender], "You are not part of this product's history");
        productHistory[id][participant] = true;
    }

    function getProduct(uint256 id) public view returns (Product memory) {
        return products[id];
    }

    function isPartOfHistory(uint256 id, address participant) public view returns (bool) {
        return productHistory[id][participant];
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "SupplyChain".to_string(),
            path: "src/components/SupplyChain.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './SupplyChain.css';

const SupplyChain = ({ web3, contract }) => {
  const [products, setProducts] = useState([]);
  const [productName, setProductName] = useState('');
  const [productDescription, setProductDescription] = useState('');
  const [productLocation, setProductLocation] = useState('');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadProducts();
  }, []);

  const loadProducts = async () => {
    if (!web3 || !contract) return;

    try {
      const productCount = await contract.methods.productCount().call();
      const loadedProducts = [];

      for (let i = 0; i < productCount; i++) {
        const product = await contract.methods.getProduct(i).call();
        loadedProducts.push(product);
      }

      setProducts(loadedProducts);
    } catch (error) {
      console.error('Error loading products:', error);
    }
  };

  const createProduct = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !productName || !productDescription || !productLocation) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.createProduct(productName, productDescription, productLocation).send({
        from: accounts[0]
      });

      alert('Product created successfully!');
      setProductName('');
      setProductDescription('');
      setProductLocation('');
      loadProducts();
    } catch (error) {
      console.error('Error creating product:', error);
      alert('Product creation failed!');
    } finally {
      setLoading(false);
    }
  };

  const verifyProduct = async (productId) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.verifyProduct(productId).send({
        from: accounts[0]
      });

      alert('Product verified successfully!');
      loadProducts();
    } catch (error) {
      console.error('Error verifying product:', error);
      alert('Product verification failed!');
    } finally {
      setLoading(false);
    }
  };

  const updateLocation = async (productId, newLocation) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.updateLocation(productId, newLocation).send({
        from: accounts[0]
      });

      alert('Location updated successfully!');
      loadProducts();
    } catch (error) {
      console.error('Error updating location:', error);
      alert('Location update failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="supply-chain">
      <h2>Supply Chain Management</h2>

      <div className="create-product">
        <h3>Create Product</h3>
        <form onSubmit={createProduct}>
          <input
            type="text"
            placeholder="Product name"
            value={productName}
            onChange={(e) => setProductName(e.target.value)}
            required
          />
          <textarea
            placeholder="Product description"
            value={productDescription}
            onChange={(e) => setProductDescription(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Initial location"
            value={productLocation}
            onChange={(e) => setProductLocation(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Creating...' : 'Create Product'}
          </button>
        </form>
      </div>

      <div className="products">
        <h3>Products</h3>
        {products.length === 0 ? (
          <p>No products yet. Create the first one!</p>
        ) : (
          products.map((product) => (
            <div key={product.id} className="product-card">
              <h4>{product.name}</h4>
              <p>{product.description}</p>
              <p>Manufacturer: {product.manufacturer}</p>
              <p>Manufacture Date: {new Date(parseInt(product.manufactureDate) * 1000).toLocaleString()}</p>
              <p>Current Location: {product.currentLocation}</p>
              <p>Status: {product.verified ? 'Verified' : 'Unverified'}</p>
              {!product.verified && (
                <button onClick={() => verifyProduct(product.id)} disabled={loading}>
                  {loading ? 'Verifying...' : 'Verify Product'}
                </button>
              )}
              <button onClick={() => {
                const newLocation = prompt('Enter new location:');
                if (newLocation) updateLocation(product.id, newLocation);
              }} disabled={loading}>
                {loading ? 'Updating...' : 'Update Location'}
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default SupplyChain;
"#.to_string(),
            component_type: "supply_chain".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying SupplyChain with the account:', deployer.address);

  const SupplyChain = await ethers.getContractFactory('SupplyChain');
  const supplyChain = await SupplyChain.deploy();

  await supplyChain.deployed();

  console.log('SupplyChain deployed to:', supplyChain.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "supply-chain".to_string(),
            name: "Supply Chain Management".to_string(),
            description: "A decentralized supply chain management system for product tracking and verification".to_string(),
            dapp_type: "Supply Chain".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![supply_chain_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建医疗健康模板
    fn create_healthcare_template(&self) -> DappTemplate {
        let healthcare_contract = SmartContractTemplate {
            name: "Healthcare".to_string(),
            path: "contracts/Healthcare.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract Healthcare {
    struct MedicalRecord {
        uint256 id;
        address patient;
        address doctor;
        string diagnosis;
        string treatment;
        uint256 recordDate;
        bool accessible;
    }

    mapping(uint256 => MedicalRecord) public medicalRecords;
    mapping(address => uint256[]) public patientRecords;
    mapping(uint256 => mapping(address => bool)) public recordAccess;
    uint256 public recordCount;

    event RecordCreated(uint256 id, address patient, address doctor);
    event AccessGranted(uint256 recordId, address grantee);
    event AccessRevoked(uint256 recordId, address revokee);

    function createRecord(address patient, string memory diagnosis, string memory treatment) public {
        uint256 id = recordCount;
        recordCount++;

        medicalRecords[id] = MedicalRecord({
            id: id,
            patient: patient,
            doctor: msg.sender,
            diagnosis: diagnosis,
            treatment: treatment,
            recordDate: block.timestamp,
            accessible: true
        });

        patientRecords[patient].push(id);
        recordAccess[id][patient] = true;
        recordAccess[id][msg.sender] = true;

        emit RecordCreated(id, patient, msg.sender);
    }

    function grantAccess(uint256 recordId, address grantee) public {
        require(recordAccess[recordId][msg.sender], "You don't have access to this record");
        recordAccess[recordId][grantee] = true;
        emit AccessGranted(recordId, grantee);
    }

    function revokeAccess(uint256 recordId, address revokee) public {
        require(recordAccess[recordId][msg.sender], "You don't have access to this record");
        recordAccess[recordId][revokee] = false;
        emit AccessRevoked(recordId, revokee);
    }

    function getRecord(uint256 recordId) public view returns (MedicalRecord memory) {
        require(recordAccess[recordId][msg.sender], "You don't have access to this record");
        return medicalRecords[recordId];
    }

    function getPatientRecords(address patient) public view returns (uint256[] memory) {
        return patientRecords[patient];
    }

    function hasAccess(uint256 recordId, address user) public view returns (bool) {
        return recordAccess[recordId][user];
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "Healthcare".to_string(),
            path: "src/components/Healthcare.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './Healthcare.css';

const Healthcare = ({ web3, contract }) => {
  const [records, setRecords] = useState([]);
  const [patientAddress, setPatientAddress] = useState('');
  const [diagnosis, setDiagnosis] = useState('');
  const [treatment, setTreatment] = useState('');
  const [grantAddress, setGrantAddress] = useState('');
  const [selectedRecordId, setSelectedRecordId] = useState(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadRecords();
  }, []);

  const loadRecords = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      const patientRecords = await contract.methods.getPatientRecords(userAddress).call();
      const loadedRecords = [];

      for (let i = 0; i < patientRecords.length; i++) {
        try {
          const record = await contract.methods.getRecord(patientRecords[i]).call();
          loadedRecords.push(record);
        } catch (error) {
          // Skip records we don't have access to
        }
      }

      setRecords(loadedRecords);
    } catch (error) {
      console.error('Error loading records:', error);
    }
  };

  const createRecord = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !patientAddress || !diagnosis || !treatment) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.createRecord(patientAddress, diagnosis, treatment).send({
        from: accounts[0]
      });

      alert('Medical record created successfully!');
      setPatientAddress('');
      setDiagnosis('');
      setTreatment('');
      loadRecords();
    } catch (error) {
      console.error('Error creating record:', error);
      alert('Medical record creation failed!');
    } finally {
      setLoading(false);
    }
  };

  const grantAccess = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !selectedRecordId || !grantAddress) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.grantAccess(selectedRecordId, grantAddress).send({
        from: accounts[0]
      });

      alert('Access granted successfully!');
      setGrantAddress('');
      setSelectedRecordId(null);
    } catch (error) {
      console.error('Error granting access:', error);
      alert('Access grant failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="healthcare">
      <h2>Healthcare Records</h2>

      <div className="create-record">
        <h3>Create Medical Record</h3>
        <form onSubmit={createRecord}>
          <input
            type="text"
            placeholder="Patient address"
            value={patientAddress}
            onChange={(e) => setPatientAddress(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Diagnosis"
            value={diagnosis}
            onChange={(e) => setDiagnosis(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Treatment"
            value={treatment}
            onChange={(e) => setTreatment(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Creating...' : 'Create Record'}
          </button>
        </form>
      </div>

      <div className="grant-access">
        <h3>Grant Access to Record</h3>
        <form onSubmit={grantAccess}>
          <select
            value={selectedRecordId || ''}
            onChange={(e) => setSelectedRecordId(e.target.value)}
            required
          >
            <option value="">Select Record</option>
            {records.map((record) => (
              <option key={record.id} value={record.id}>
                Record #{record.id} - {record.diagnosis}
              </option>
            ))}
          </select>
          <input
            type="text"
            placeholder="Address to grant access"
            value={grantAddress}
            onChange={(e) => setGrantAddress(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Granting...' : 'Grant Access'}
          </button>
        </form>
      </div>

      <div className="medical-records">
        <h3>Your Medical Records</h3>
        {records.length === 0 ? (
          <p>No medical records found.</p>
        ) : (
          records.map((record) => (
            <div key={record.id} className="record-card">
              <h4>Record #{record.id}</h4>
              <p>Patient: {record.patient}</p>
              <p>Doctor: {record.doctor}</p>
              <p>Diagnosis: {record.diagnosis}</p>
              <p>Treatment: {record.treatment}</p>
              <p>Record Date: {new Date(parseInt(record.recordDate) * 1000).toLocaleString()}</p>
              <p>Access: {record.accessible ? 'Accessible' : 'Restricted'}</p>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default Healthcare;
"#
            .to_string(),
            component_type: "healthcare".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying Healthcare with the account:', deployer.address);

  const Healthcare = await ethers.getContractFactory('Healthcare');
  const healthcare = await Healthcare.deploy();

  await healthcare.deployed();

  console.log('Healthcare deployed to:', healthcare.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "healthcare".to_string(),
            name: "Healthcare Records".to_string(),
            description: "A decentralized healthcare record management system with access control"
                .to_string(),
            dapp_type: "Healthcare".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![healthcare_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建教育模板
    fn create_education_template(&self) -> DappTemplate {
        let education_contract = SmartContractTemplate {
            name: "Education".to_string(),
            path: "contracts/Education.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract Education {
    struct Certificate {
        uint256 id;
        string studentName;
        address studentAddress;
        string courseName;
        string institution;
        uint256 completionDate;
        bool verified;
    }

    mapping(uint256 => Certificate) public certificates;
    mapping(address => uint256[]) public studentCertificates;
    uint256 public certificateCount;

    event CertificateIssued(uint256 id, address student, string course);
    event CertificateVerified(uint256 id);

    function issueCertificate(address student, string memory studentName, string memory courseName, string memory institution) public {
        uint256 id = certificateCount;
        certificateCount++;

        certificates[id] = Certificate({
            id: id,
            studentName: studentName,
            studentAddress: student,
            courseName: courseName,
            institution: institution,
            completionDate: block.timestamp,
            verified: true
        });

        studentCertificates[student].push(id);

        emit CertificateIssued(id, student, courseName);
        emit CertificateVerified(id);
    }

    function verifyCertificate(uint256 id) public view returns (bool) {
        return certificates[id].verified;
    }

    function getCertificate(uint256 id) public view returns (Certificate memory) {
        return certificates[id];
    }

    function getStudentCertificates(address student) public view returns (uint256[] memory) {
        return studentCertificates[student];
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "Education".to_string(),
            path: "src/components/Education.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './Education.css';

const Education = ({ web3, contract }) => {
  const [certificates, setCertificates] = useState([]);
  const [studentAddress, setStudentAddress] = useState('');
  const [studentName, setStudentName] = useState('');
  const [courseName, setCourseName] = useState('');
  const [institution, setInstitution] = useState('');
  const [verifyId, setVerifyId] = useState('');
  const [verificationResult, setVerificationResult] = useState(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadCertificates();
  }, []);

  const loadCertificates = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      const studentCertificates = await contract.methods.getStudentCertificates(userAddress).call();
      const loadedCertificates = [];

      for (let i = 0; i < studentCertificates.length; i++) {
        const certificate = await contract.methods.getCertificate(studentCertificates[i]).call();
        loadedCertificates.push(certificate);
      }

      setCertificates(loadedCertificates);
    } catch (error) {
      console.error('Error loading certificates:', error);
    }
  };

  const issueCertificate = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !studentAddress || !studentName || !courseName || !institution) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.issueCertificate(studentAddress, studentName, courseName, institution).send({
        from: accounts[0]
      });

      alert('Certificate issued successfully!');
      setStudentAddress('');
      setStudentName('');
      setCourseName('');
      setInstitution('');
    } catch (error) {
      console.error('Error issuing certificate:', error);
      alert('Certificate issuance failed!');
    } finally {
      setLoading(false);
    }
  };

  const verifyCertificate = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !verifyId) return;

    setLoading(true);
    try {
      const isVerified = await contract.methods.verifyCertificate(verifyId).call();
      const certificate = await contract.methods.getCertificate(verifyId).call();
      setVerificationResult({ certificate, isVerified });
    } catch (error) {
      console.error('Error verifying certificate:', error);
      alert('Certificate verification failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="education">
      <h2>Educational Certificates</h2>

      <div className="issue-certificate">
        <h3>Issue Certificate</h3>
        <form onSubmit={issueCertificate}>
          <input
            type="text"
            placeholder="Student address"
            value={studentAddress}
            onChange={(e) => setStudentAddress(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Student name"
            value={studentName}
            onChange={(e) => setStudentName(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Course name"
            value={courseName}
            onChange={(e) => setCourseName(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Institution"
            value={institution}
            onChange={(e) => setInstitution(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Issuing...' : 'Issue Certificate'}
          </button>
        </form>
      </div>

      <div className="verify-certificate">
        <h3>Verify Certificate</h3>
        <form onSubmit={verifyCertificate}>
          <input
            type="number"
            placeholder="Certificate ID"
            value={verifyId}
            onChange={(e) => setVerifyId(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Verifying...' : 'Verify Certificate'}
          </button>
        </form>
        {verificationResult && (
          <div className="verification-result">
            <h4>Verification Result</h4>
            <p>Certificate ID: {verificationResult.certificate.id}</p>
            <p>Student: {verificationResult.certificate.studentName}</p>
            <p>Course: {verificationResult.certificate.courseName}</p>
            <p>Institution: {verificationResult.certificate.institution}</p>
            <p>Completion Date: {new Date(parseInt(verificationResult.certificate.completionDate) * 1000).toLocaleString()}</p>
            <p>Status: {verificationResult.isVerified ? 'Verified' : 'Not Verified'}</p>
          </div>
        )}
      </div>

      <div className="certificates">
        <h3>Your Certificates</h3>
        {certificates.length === 0 ? (
          <p>No certificates found.</p>
        ) : (
          certificates.map((certificate) => (
            <div key={certificate.id} className="certificate-card">
              <h4>Certificate #{certificate.id}</h4>
              <p>Student: {certificate.studentName}</p>
              <p>Course: {certificate.courseName}</p>
              <p>Institution: {certificate.institution}</p>
              <p>Completion Date: {new Date(parseInt(certificate.completionDate) * 1000).toLocaleString()}</p>
              <p>Status: {certificate.verified ? 'Verified' : 'Not Verified'}</p>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default Education;
"#.to_string(),
            component_type: "education".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying Education with the account:', deployer.address);

  const Education = await ethers.getContractFactory('Education');
  const education = await Education.deploy();

  await education.deployed();

  console.log('Education deployed to:', education.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "education".to_string(),
            name: "Educational Certificates".to_string(),
            description: "A decentralized education certificate management system for issuing and verifying certificates".to_string(),
            dapp_type: "Education".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![education_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建房地产模板
    fn create_real_estate_template(&self) -> DappTemplate {
        let real_estate_contract = SmartContractTemplate {
            name: "RealEstate".to_string(),
            path: "contracts/RealEstate.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract RealEstate {
    struct Property {
        uint256 id;
        string name;
        string description;
        string location;
        address owner;
        uint256 price;
        bool forSale;
        bool verified;
    }

    mapping(uint256 => Property) public properties;
    uint256 public propertyCount;

    event PropertyCreated(uint256 id, string name, address owner);
    event PropertyTransferred(uint256 id, address oldOwner, address newOwner);
    event PropertyListed(uint256 id, uint256 price);
    event PropertySold(uint256 id, address buyer, uint256 price);

    function createProperty(string memory name, string memory description, string memory location, uint256 price) public {
        uint256 id = propertyCount;
        propertyCount++;

        properties[id] = Property({
            id: id,
            name: name,
            description: description,
            location: location,
            owner: msg.sender,
            price: price,
            forSale: true,
            verified: true
        });

        emit PropertyCreated(id, name, msg.sender);
        emit PropertyListed(id, price);
    }

    function buyProperty(uint256 id) public payable {
        Property storage property = properties[id];
        require(property.forSale, "Property not for sale");
        require(msg.value >= property.price, "Insufficient funds");
        require(property.owner != msg.sender, "Cannot buy your own property");

        address oldOwner = property.owner;
        property.owner = msg.sender;
        property.forSale = false;

        payable(oldOwner).transfer(msg.value);

        emit PropertyTransferred(id, oldOwner, msg.sender);
        emit PropertySold(id, msg.sender, msg.value);
    }

    function listProperty(uint256 id, uint256 price) public {
        require(properties[id].owner == msg.sender, "Not the owner");
        Property storage property = properties[id];
        property.price = price;
        property.forSale = true;
        emit PropertyListed(id, price);
    }

    function getProperty(uint256 id) public view returns (Property memory) {
        return properties[id];
    }

    function getPropertiesForSale() public view returns (uint256[] memory) {
        uint256 count = 0;
        for (uint256 i = 0; i < propertyCount; i++) {
            if (properties[i].forSale) {
                count++;
            }
        }

        uint256[] memory result = new uint256[](count);
        uint256 index = 0;
        for (uint256 i = 0; i < propertyCount; i++) {
            if (properties[i].forSale) {
                result[index] = i;
                index++;
            }
        }

        return result;
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "RealEstate".to_string(),
            path: "src/components/RealEstate.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './RealEstate.css';

const RealEstate = ({ web3, contract }) => {
  const [properties, setProperties] = useState([]);
  const [propertyName, setPropertyName] = useState('');
  const [propertyDescription, setPropertyDescription] = useState('');
  const [propertyLocation, setPropertyLocation] = useState('');
  const [propertyPrice, setPropertyPrice] = useState('');
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadProperties();
  }, []);

  const loadProperties = async () => {
    if (!web3 || !contract) return;

    try {
      const forSaleProperties = await contract.methods.getPropertiesForSale().call();
      const loadedProperties = [];

      for (let i = 0; i < forSaleProperties.length; i++) {
        const property = await contract.methods.getProperty(forSaleProperties[i]).call();
        loadedProperties.push(property);
      }

      setProperties(loadedProperties);
    } catch (error) {
      console.error('Error loading properties:', error);
    }
  };

  const createProperty = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !propertyName || !propertyDescription || !propertyLocation || !propertyPrice) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();
      const price = web3.utils.toWei(propertyPrice, 'ether');

      await contract.methods.createProperty(propertyName, propertyDescription, propertyLocation, price).send({
        from: accounts[0]
      });

      alert('Property created successfully!');
      setPropertyName('');
      setPropertyDescription('');
      setPropertyLocation('');
      setPropertyPrice('');
      loadProperties();
    } catch (error) {
      console.error('Error creating property:', error);
      alert('Property creation failed!');
    } finally {
      setLoading(false);
    }
  };

  const buyProperty = async (propertyId, price) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.buyProperty(propertyId).send({
        from: accounts[0],
        value: price
      });

      alert('Property purchased successfully!');
      loadProperties();
    } catch (error) {
      console.error('Error buying property:', error);
      alert('Property purchase failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="real-estate">
      <h2>Real Estate Marketplace</h2>

      <div className="create-property">
        <h3>Create Property</h3>
        <form onSubmit={createProperty}>
          <input
            type="text"
            placeholder="Property name"
            value={propertyName}
            onChange={(e) => setPropertyName(e.target.value)}
            required
          />
          <textarea
            placeholder="Property description"
            value={propertyDescription}
            onChange={(e) => setPropertyDescription(e.target.value)}
            required
          />
          <input
            type="text"
            placeholder="Location"
            value={propertyLocation}
            onChange={(e) => setPropertyLocation(e.target.value)}
            required
          />
          <input
            type="number"
            step="0.01"
            placeholder="Price (ETH)"
            value={propertyPrice}
            onChange={(e) => setPropertyPrice(e.target.value)}
            required
          />
          <button type="submit" disabled={loading}>
            {loading ? 'Creating...' : 'Create Property'}
          </button>
        </form>
      </div>

      <div className="properties">
        <h3>Properties for Sale</h3>
        {properties.length === 0 ? (
          <p>No properties for sale. Create the first one!</p>
        ) : (
          properties.map((property) => (
            <div key={property.id} className="property-card">
              <h4>{property.name}</h4>
              <p>{property.description}</p>
              <p>Location: {property.location}</p>
              <p>Owner: {property.owner}</p>
              <p>Price: {web3 ? web3.utils.fromWei(property.price, 'ether') : 0} ETH</p>
              <p>Status: {property.verified ? 'Verified' : 'Unverified'}</p>
              <button onClick={() => buyProperty(property.id, property.price)} disabled={loading}>
                {loading ? 'Buying...' : 'Buy Property'}
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default RealEstate;
"#.to_string(),
            component_type: "real_estate".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying RealEstate with the account:', deployer.address);

  const RealEstate = await ethers.getContractFactory('RealEstate');
  const realEstate = await RealEstate.deploy();

  await realEstate.deployed();

  console.log('RealEstate deployed to:', realEstate.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "real-estate".to_string(),
            name: "Real Estate Marketplace".to_string(),
            description: "A decentralized real estate marketplace for property listing and trading"
                .to_string(),
            dapp_type: "Real Estate".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![real_estate_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }

    /// 创建能源管理模板
    fn create_energy_template(&self) -> DappTemplate {
        let energy_contract = SmartContractTemplate {
            name: "Energy".to_string(),
            path: "contracts/Energy.sol".to_string(),
            content: r#"// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract Energy {
    struct EnergyTransaction {
        uint256 id;
        address producer;
        address consumer;
        uint256 amount;
        uint256 timestamp;
        bool completed;
    }

    mapping(uint256 => EnergyTransaction) public transactions;
    mapping(address => uint256) public energyBalance;
    uint256 public transactionCount;

    event EnergyProduced(address producer, uint256 amount);
    event EnergyConsumed(address consumer, uint256 amount);
    event TransactionCreated(uint256 id, address producer, address consumer, uint256 amount);
    event TransactionCompleted(uint256 id);

    function produceEnergy(uint256 amount) public {
        energyBalance[msg.sender] += amount;
        emit EnergyProduced(msg.sender, amount);
    }

    function consumeEnergy(uint256 amount) public {
        require(energyBalance[msg.sender] >= amount, "Insufficient energy balance");
        energyBalance[msg.sender] -= amount;
        emit EnergyConsumed(msg.sender, amount);
    }

    function transferEnergy(address consumer, uint256 amount) public {
        require(energyBalance[msg.sender] >= amount, "Insufficient energy balance");

        uint256 id = transactionCount;
        transactionCount++;

        transactions[id] = EnergyTransaction({
            id: id,
            producer: msg.sender,
            consumer: consumer,
            amount: amount,
            timestamp: block.timestamp,
            completed: false
        });

        emit TransactionCreated(id, msg.sender, consumer, amount);
    }

    function completeTransaction(uint256 id) public {
        EnergyTransaction storage transaction = transactions[id];
        require(!transaction.completed, "Transaction already completed");
        require(energyBalance[transaction.producer] >= transaction.amount, "Producer has insufficient energy");

        energyBalance[transaction.producer] -= transaction.amount;
        energyBalance[transaction.consumer] += transaction.amount;
        transaction.completed = true;

        emit TransactionCompleted(id);
    }

    function getTransaction(uint256 id) public view returns (EnergyTransaction memory) {
        return transactions[id];
    }

    function getBalance(address account) public view returns (uint256) {
        return energyBalance[account];
    }
}
"#.to_string(),
            deployment_params: vec![],
        };

        let frontend_template = FrontendTemplate {
            name: "Energy".to_string(),
            path: "src/components/Energy.jsx".to_string(),
            content: r#"import React, { useState, useEffect } from 'react';
import './Energy.css';

const Energy = ({ web3, contract }) => {
  const [balance, setBalance] = useState('0');
  const [produceAmount, setProduceAmount] = useState('');
  const [consumeAmount, setConsumeAmount] = useState('');
  const [transferAddress, setTransferAddress] = useState('');
  const [transferAmount, setTransferAmount] = useState('');
  const [transactions, setTransactions] = useState([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    if (!web3 || !contract) return;

    try {
      const accounts = await web3.eth.getAccounts();
      const userAddress = accounts[0];

      // Load balance
      const userBalance = await contract.methods.getBalance(userAddress).call();
      setBalance(userBalance);

      // Load transactions
      const transactionCount = await contract.methods.transactionCount().call();
      const loadedTransactions = [];

      for (let i = 0; i < transactionCount; i++) {
        const transaction = await contract.methods.getTransaction(i).call();
        loadedTransactions.push(transaction);
      }

      setTransactions(loadedTransactions);
    } catch (error) {
      console.error('Error loading data:', error);
    }
  };

  const produceEnergy = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !produceAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.produceEnergy(produceAmount).send({
        from: accounts[0]
      });

      alert('Energy produced successfully!');
      setProduceAmount('');
      loadData();
    } catch (error) {
      console.error('Error producing energy:', error);
      alert('Energy production failed!');
    } finally {
      setLoading(false);
    }
  };

  const consumeEnergy = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !consumeAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.consumeEnergy(consumeAmount).send({
        from: accounts[0]
      });

      alert('Energy consumed successfully!');
      setConsumeAmount('');
      loadData();
    } catch (error) {
      console.error('Error consuming energy:', error);
      alert('Energy consumption failed!');
    } finally {
      setLoading(false);
    }
  };

  const transferEnergy = async (e) => {
    e.preventDefault();
    if (!web3 || !contract || !transferAddress || !transferAmount) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.transferEnergy(transferAddress, transferAmount).send({
        from: accounts[0]
      });

      alert('Energy transfer initiated successfully!');
      setTransferAddress('');
      setTransferAmount('');
      loadData();
    } catch (error) {
      console.error('Error transferring energy:', error);
      alert('Energy transfer failed!');
    } finally {
      setLoading(false);
    }
  };

  const completeTransaction = async (transactionId) => {
    if (!web3 || !contract) return;

    setLoading(true);
    try {
      const accounts = await web3.eth.getAccounts();

      await contract.methods.completeTransaction(transactionId).send({
        from: accounts[0]
      });

      alert('Transaction completed successfully!');
      loadData();
    } catch (error) {
      console.error('Error completing transaction:', error);
      alert('Transaction completion failed!');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="energy">
      <h2>Energy Management</h2>

      <div className="balance">
        <h3>Your Energy Balance</h3>
        <p>{balance} kWh</p>
      </div>

      <div className="actions">
        <div className="produce-energy">
          <h3>Produce Energy</h3>
          <form onSubmit={produceEnergy}>
            <input
              type="number"
              placeholder="Amount (kWh)"
              value={produceAmount}
              onChange={(e) => setProduceAmount(e.target.value)}
              required
            />
            <button type="submit" disabled={loading}>
              {loading ? 'Producing...' : 'Produce Energy'}
            </button>
          </form>
        </div>

        <div className="consume-energy">
          <h3>Consume Energy</h3>
          <form onSubmit={consumeEnergy}>
            <input
              type="number"
              placeholder="Amount (kWh)"
              value={consumeAmount}
              onChange={(e) => setConsumeAmount(e.target.value)}
              required
            />
            <button type="submit" disabled={loading}>
              {loading ? 'Consuming...' : 'Consume Energy'}
            </button>
          </form>
        </div>

        <div className="transfer-energy">
          <h3>Transfer Energy</h3>
          <form onSubmit={transferEnergy}>
            <input
              type="text"
              placeholder="Recipient address"
              value={transferAddress}
              onChange={(e) => setTransferAddress(e.target.value)}
              required
            />
            <input
              type="number"
              placeholder="Amount (kWh)"
              value={transferAmount}
              onChange={(e) => setTransferAmount(e.target.value)}
              required
            />
            <button type="submit" disabled={loading}>
              {loading ? 'Transferring...' : 'Transfer Energy'}
            </button>
          </form>
        </div>
      </div>

      <div className="transactions">
        <h3>Energy Transactions</h3>
        {transactions.length === 0 ? (
          <p>No transactions yet.</p>
        ) : (
          transactions.map((transaction) => (
            <div key={transaction.id} className="transaction-card">
              <h4>Transaction #{transaction.id}</h4>
              <p>Producer: {transaction.producer}</p>
              <p>Consumer: {transaction.consumer}</p>
              <p>Amount: {transaction.amount} kWh</p>
              <p>Timestamp: {new Date(parseInt(transaction.timestamp) * 1000).toLocaleString()}</p>
              <p>Status: {transaction.completed ? 'Completed' : 'Pending'}</p>
              {!transaction.completed && (
                <button onClick={() => completeTransaction(transaction.id)} disabled={loading}>
                  {loading ? 'Completing...' : 'Complete Transaction'}
                </button>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
};

export default Energy;
"#
            .to_string(),
            component_type: "energy".to_string(),
        };

        let mut config_templates = HashMap::new();
        config_templates.insert(
            "hardhat.config.js".to_string(),
            r#"require('@nomicfoundation/hardhat-toolbox');

module.exports = {
  solidity: '0.8.0',
  networks: {
    hardhat: {},
    localhost: {
      url: 'http://127.0.0.1:8545'
    }
  }
};
"#
            .to_string(),
        );

        let deployment_templates = vec![
            r#"async function main() {
  const [deployer] = await ethers.getSigners();

  console.log('Deploying Energy with the account:', deployer.address);

  const Energy = await ethers.getContractFactory('Energy');
  const energy = await Energy.deploy();

  await energy.deployed();

  console.log('Energy deployed to:', energy.address);
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });
"#
            .to_string(),
        ];

        DappTemplate {
            id: "energy".to_string(),
            name: "Energy Management".to_string(),
            description: "A decentralized energy management system for peer-to-peer energy trading"
                .to_string(),
            dapp_type: "Energy".to_string(),
            blockchain: "Ethereum".to_string(),
            frontend_framework: "React".to_string(),
            smart_contract_templates: vec![energy_contract],
            frontend_templates: vec![frontend_template],
            config_templates,
            deployment_templates,
        }
    }
}

/// 创建默认的 DAPP 模板库
pub fn default_template_library() -> DappTemplateLibrary {
    DappTemplateLibrary::new()
}

/// 示例使用
pub fn example_usage() {
    let library = default_template_library();

    // Get all templates
    let templates = library.get_all_templates();
    println!("Available templates:");
    for template in templates {
        println!("- {}: {}", template.id, template.name);
    }

    // Get a specific template
    if let Some(template) = library.get_template("defi-lending") {
        println!("\nDefi Lending Template:");
        println!("Name: {}", template.name);
        println!("Description: {}", template.description);
        println!(
            "Smart contracts: {}",
            template.smart_contract_templates.len()
        );
        println!("Frontend templates: {}", template.frontend_templates.len());
    }
}
